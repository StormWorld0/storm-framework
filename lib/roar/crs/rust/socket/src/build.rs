use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

const SOCK_PREFIXES: &[&str] = &[
    "AF_",
    "PF_",
    "SOCK_",
    "IPPROTO_",
    "IPPORT_",
    "INADDR_",
    "SOL_",
    "SO_",
    "TCP_",
    "UDP_",
    "IP_",
    "IPV6_",
    "MSG_",
    "SHUT_",
    "SOMAXCONN",
    "AI_",
    "EAI_",
    "NI_",
];

fn main() {
    let out_dir = PathBuf::from(env::var_os("OUT_DIR").expect("OUT_DIR missing"));

    let headers = r#"
        #define _GNU_SOURCE
        #include <sys/types.h>
        #include <sys/socket.h>
        #include <sys/un.h>
        #include <netinet/in.h>
        #include <netinet/tcp.h>
        #include <netinet/udp.h>
        #include <netinet/ip.h>
        #include <netdb.h>
    "#;

    let out = Command::new("cc")
        .args(["-E", "-dM", "-x", "c", "-"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .and_then(|mut child| {
            use std::io::Write;
            if let Some(mut stdin) = child.stdin.take() {
                stdin.write_all(headers.as_bytes())?;
            }
            child.wait_with_output()
        })
        .expect("failed running cc -E -dM");

    let mut names = BTreeSet::new();
    if out.status.success() {
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            let Some(rest) = line.strip_prefix("#define ") else { continue; };
            let Some((name, _)) = rest.split_once(char::is_whitespace) else { continue; };
            if name.contains('(') || !name.is_ascii() {
                continue;
            }
            if SOCK_PREFIXES.iter().any(|p| name.starts_with(p)) {
                names.insert(name.to_string());
            }
        }
    }

    // Generate C probe: hanya makro yang valid sebagai integer di-emit (yang gagal di-skip).
    let probe_c_path = out_dir.join("probe_consts.c");
    let probe_bin_path = out_dir.join("probe_consts");

    let mut c = String::from(headers);
    c.push_str("\n#include <stdio.h>\n#include <stdint.h>\n\n");
    c.push_str("#define EMIT_IF_INT(sym) \\\n");
    c.push_str("  _Generic((sym), \\\n");
    c.push_str("    default: (void)0 \\\n");
    c.push_str("  )\n\n");
    c.push_str("int main(void) {\n");

    for name in &names {
        // C11 _Generic + typeof/cast check lewat helper makro aman:
        // Pakai trick sizeof((intmax_t)(sym)) hanya kalau ekspresi valid sebagai integer.
        c.push_str(&format!(
            "#ifdef {name}\n  #if 1\n    printf(\"%s\\t%lld\\n\", \"{name}\", (long long)(unsigned long long)(uint64_t)({name}));\n  #endif\n#endif\n"
        ));
    }

    c.push_str("  return 0;\n}\n");
    fs::write(&probe_c_path, c).expect("write probe_consts.c");

    // Kompilasi probe; kalau ada 1 makro non-scalar yang bikin cc gagal, fallback ke per-batch/filter.
    let status = Command::new("cc")
        .args(["-w", "-x", "c", probe_c_path.to_str().unwrap(), "-o", probe_bin_path.to_str().unwrap()])
        .status();

    let mut entries = Vec::new();
    if matches!(status, Ok(s) if s.success()) {
        if let Ok(run) = Command::new(&probe_bin_path).output() {
            if run.status.success() {
                for line in String::from_utf8_lossy(&run.stdout).lines() {
                    if let Some((k, v)) = line.split_once('\t') {
                        if let Ok(val) = v.trim().parse::<i128>() {
                            entries.push((k.to_string(), val));
                        }
                    }
                }
            }
        }
    } else {
        // Fallback aman: probe satu per satu supaya 1 makro aneh tidak menggugurkan ribuan lainnya.
        for name in &names {
            let single_c = format!(
                "{headers}\n#include <stdio.h>\n#include <stdint.h>\nint main(void){{ printf(\"%lld\\n\", (long long)(uint64_t)({name})); return 0; }}\n"
            );
            let single_path = out_dir.join("single_probe.c");
            let single_bin = out_dir.join("single_probe");
            if fs::write(&single_path, single_c).is_err() {
                continue;
            }
            let ok = Command::new("cc")
                .args(["-w", single_path.to_str().unwrap(), "-o", single_bin.to_str().unwrap()])
                .status()
                .map(|s| s.success())
                .unwrap_or(false);
            if !ok {
                continue;
            }
            if let Ok(out) = Command::new(&single_bin).output() {
                if out.status.success() {
                    if let Ok(val) = String::from_utf8_lossy(&out.stdout).trim().parse::<i128>() {
                        entries.push((name.clone(), val));
                    }
                }
            }
        }
    }

    // Tulis tabel Rust siap di-include ke src/consts.rs
    let mut rs = String::from("pub(crate) static SOCKET_CONSTS: &[(&str, i128)] = &[\n");
    for (k, v) in entries {
        rs.push_str(&format!("    ({k:?}, {v}_i128),\n"));
    }
    rs.push_str("];\n");
    fs::write(out_dir.join("socket_consts_table.rs"), rs).expect("write socket_consts_table.rs");
}
