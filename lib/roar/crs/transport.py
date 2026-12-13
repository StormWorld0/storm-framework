# -- https://github.com/StormWorld0/storm-framework
# -- License SMF
# -- Author: zxelzy

import os
import socket
import subprocess
import threading
import uuid
import msgpack
import smf

from ..calling import call_bin
from apps.utility.colors import CC
from lib.smf.core.manage import PIDManager as pid


class CRSD:
    """IPC via Unix Domain Socket + MessagePack (Thread-Safe & Correlation by msg_id)."""

    _process = None
    _sock: socket.socket | None = None
    _sock_path: str = "/tmp/_crs_engine.sock"  # Disarankan /run/<app>/crs_engine.sock

    _init_lock = threading.Lock()
    _write_lock = threading.Lock()
    _dict_lock = threading.Lock()

    _pending_requests: dict[str, threading.Event] = {}
    _pending_stderr: dict[str, list[str]] = {}
    _responses: dict[str, dict] = {}

    _reader_thread: threading.Thread | None = None
    _stderr_thread: threading.Thread | None = None

    @classmethod
    def _cleanup_socket_file(cls, path: str):
        # Hindari unlink jika ada socket aktif; bersihkan hanya stale file saat startup
        if os.path.exists(path):
            try:
                os.unlink(path)
            except OSError:
                pass

    @classmethod
    def _connect_uds(cls, path: str, timeout: float = 5.0) -> socket.socket:
        deadline = os.times().elapsed  # Gunakan time.monotonic() di produksi
        import time

        end_time = time.monotonic() + timeout
        last_err = None
        while time.monotonic() < end_time:
            s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
            try:
                s.settimeout(1.0)
                s.connect(path)
                s.settimeout(None)  # Blocking read di dedicated reader thread
                return s
            except OSError as e:
                last_err = e
                s.close()
                time.sleep(0.02)
        raise ConnectionError(f"Failed to connect UDS {path}: {last_err}")

    @classmethod
    def _turn_on_process(cls) -> socket.socket | None:
        if (
            cls._process is not None
            and cls._process.poll() is None
            and cls._sock is not None
        ):
            return cls._sock

        with cls._init_lock:
            if (
                cls._process is not None
                and cls._process.poll() is None
                and cls._sock is not None
            ):
                return cls._sock

            binary_path = call_bin("crs_engine")
            if not os.path.exists(binary_path):
                smf.printf(f"[!]{CC.YELLOW} Binary not found =>{CC.RESET}", binary_path)
                smf.printd("Binary does not exist", binary_path, level="WARN")
                return None

            cls._cleanup_socket_file(cls._sock_path)

            # crs_engine menerima --sock <path> dan listen di UDS
            proc = subprocess.Popen(
                [binary_path, "--sock", cls._sock_path],
                stdin=subprocess.DEVNULL,
                stdout=subprocess.DEVNULL,
                stderr=subprocess.PIPE,
                text=True,
                bufsize=1,
            )
            cls._process = proc
            pid.prepare("crs_engine", proc.pid)

            try:
                sock = cls._connect_uds(cls._sock_path, timeout=5.0)
            except Exception as e:
                smf.printd("Failed connecting to crs_engine UDS", e, level="ERROR")
                proc.terminate()
                cls._process = None
                return None

            cls._sock = sock

            if cls._reader_thread is None or not cls._reader_thread.is_alive():
                cls._reader_thread = threading.Thread(
                    target=cls._uds_reader,
                    args=(proc, sock),
                    name="_crs_uds_reader",
                    daemon=True,
                )
                cls._reader_thread.start()

            if cls._stderr_thread is None or not cls._stderr_thread.is_alive():
                cls._stderr_thread = threading.Thread(
                    target=cls._stderr_reader,
                    args=(proc,),
                    name="_crs_stderr",
                    daemon=True,
                )
                cls._stderr_thread.start()

            return cls._sock

    @classmethod
    def _uds_reader(cls, my_proc, my_sock: socket.socket):
        unpacker = msgpack.Unpacker(raw=False, max_buffer_size=64 * 1024 * 1024)
        try:
            while my_proc and my_proc.poll() is None:
                chunk = my_sock.recv(65536)
                if not chunk:
                    break

                unpacker.feed(chunk)
                for res_dict in unpacker:
                    if not isinstance(res_dict, dict):
                        continue

                    msg_id = res_dict.get("msg_id")
                    smf.printd("Response Dict CRS", res_dict, level="DEBUG")

                    if msg_id:
                        with cls._dict_lock:
                            if msg_id in cls._pending_requests:
                                cls._responses[msg_id] = res_dict
                                cls._pending_requests[msg_id].set()
        except (
            OSError,
            msgpack.exceptions.UnpackValueError,
            msgpack.exceptions.ExtraData,
        ):
            pass
        except Exception as e:
            smf.printd("Error in CRS UDS reader", e, level="ERROR")
        finally:
            try:
                my_sock.close()
            except OSError:
                pass

            with cls._init_lock:
                if cls._sock is my_sock:
                    cls._sock = None
                if cls._process is my_proc:
                    cls._process = None

            with cls._dict_lock:
                for event in cls._pending_requests.values():
                    event.set()

    @classmethod
    def _stderr_reader(cls, my_proc):
        try:
            while my_proc and my_proc.poll() is None:
                line = my_proc.stderr.readline()
                if not line:
                    break
                line_str = line.strip()
                if line_str:
                    smf.printd("CRS Engine STDERR", line_str, level="WARN")
                    with cls._dict_lock:
                        for err_list in cls._pending_stderr.values():
                            err_list.append(line_str)
        except (OSError, ValueError):
            pass
        finally:
            with cls._init_lock:
                if cls._process is my_proc:
                    cls._process = None

    @classmethod
    def send_data(cls, data: dict) -> tuple[dict, dict]:
        sock = cls._turn_on_process()
        if not sock:
            return {"status": "ERROR", "message": "Engine binary not running"}, {}

        msg_id = uuid.uuid4().hex
        req_payload = dict(
            data
        )  # Hindari mutasi tak terduga pada dict pemanggil jika perlu
        req_payload["msg_id"] = msg_id
        timeout = req_payload.get("timeout", None)
        event = threading.Event()

        with cls._dict_lock:
            cls._pending_requests[msg_id] = event
            cls._pending_stderr[msg_id] = []

        try:
            packed: bytes = msgpack.packb(req_payload, use_bin_type=True)
            smf.printd("Input MsgPack bytes len CRS", len(packed), level="DEBUG")

            try:
                with cls._write_lock:
                    sock.sendall(packed)
            except (BrokenPipeError, ConnectionResetError, OSError):
                pid.reap_zombie()
                return {
                    "status": "BROKEN",
                    "message": "Write IPC experienced BrokenPipe",
                }, {}

            req_timeout = None if timeout is None else timeout + 1.0
            wait_interval = 0.5
            elapsed = 0.0

            if req_timeout is None:
                while cls._process and cls._process.poll() is None and cls._sock is sock:
                    if event.wait(timeout=wait_interval):
                        break
                else:
                    return {
                        "status": "ERROR",
                        "message": "Engine crashed while waiting for infinite response",
                    }, {}
            else:
                while elapsed < req_timeout:
                    if event.wait(timeout=wait_interval):
                        break
                    if (
                        cls._process is None
                        or cls._process.poll() is not None
                        or cls._sock is not sock
                    ):
                        return {
                            "status": "ERROR",
                            "message": "Engine crashed while waiting for response",
                        }, {}
                    elapsed += wait_interval
                else:
                    return {
                        "status": "TIMEOUT",
                        "message": f"IPC Timeout ({req_timeout:.1f}s)",
                    }, {}

            with cls._dict_lock:
                res_dict = cls._responses.pop(
                    msg_id, {"status": "ERROR", "message": "Response lost or engine died"}
                )
                stderr_lines = cls._pending_stderr.pop(msg_id, [])

            res_err = {}
            if stderr_lines:
                res_err = {
                    "status": "ALERT",
                    "message": " | ".join(stderr_lines),
                }

            return res_dict, res_err
        except (BrokenPipeError, ConnectionResetError, OSError):
            pid.reap_zombie()
            return {
                "status": "BROKEN",
                "message": "(CRS.send) experienced BrokenPipe",
            }, {}
        except Exception as e:
            pid.reap_zombie()
            smf.printd("Error send IPC CRS", e, level="ERROR")
            return {"status": "ERROR", "message": str(e)}, {}
        finally:
            with cls._dict_lock:
                cls._pending_requests.pop(msg_id, None)
                cls._pending_stderr.pop(msg_id, None)
                cls._responses.pop(msg_id, None)
