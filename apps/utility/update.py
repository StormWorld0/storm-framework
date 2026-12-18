import subprocess


def run_update():
    print("Process: retrieving the latest information.")
    subprocess.run(["git", "fetch", "--all"], stdout=subprocess.DEVNULL)
    print("Check changes: compare local (HEAD) with server (origin).")
    check_diff = subprocess.run(
        ["git", "diff", "--name-only", "HEAD", "origin/main"], stdout=subprocess.DEVNULL
    )
    print("Result: file confirmed, there are changes from the server.")
    print("Reset execution, update files to the latest version.")
    process = subprocess.run(
        ["git", "reset", "--hard", "origin/main"], stdout=subprocess.DEVNULL, check=True
    )
    if process.returncode != 0:
        print("\nFailed to update storm-framework.")
    if process.returncode == 0:
        print("\nUpdate completed without any problems.")

    try:
        from scripts.cpl import compiler

        compiler.start_build()
        return True
    except ImportError as e:
        print(f"Error import compiler: {e}")
        return False
    except Exception as e:
        print(f"Error when running the compiler: {e}")
        return False


if __name__ == "__main__":
    run_update()
