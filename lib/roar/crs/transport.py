# -- https://github.com/StormWorld0/storm-framework
# -- License SMF
# -- Author: zxelzy

from dataclasses import dataclass, field
from typing import TypedDict
import os
import select
import socket
import subprocess
import threading
import time
import uuid
import msgpack
import smf

from ..calling import call_bin
from apps.utility.colors import CC
from lib.smf.core.manage import PIDManager as pid

POOL_SIZE = 6


@dataclass
class _UDSConnSlot:
    slot_id: int
    sock: socket.socket
    write_lock: threading.Lock = field(default_factory=threading.Lock)
    healthy: bool = True
    reader_thread: threading.Thread | None = None


class PendingReq(TypedDict):
    event: threading.Event
    slot_id: int
    closed: bool


class CRSD:
    """IPC via Linux Abstract UDS Pool + MessagePack (Thread-Safe & Correlation by msg_id)."""

    _process: subprocess.Popen | None = None
    _sock_name: str | None = None
    _pool: list[_UDSConnSlot] = []
    _rr_index: int = 0

    _init_lock = threading.Lock()
    _pool_lock = threading.Lock()
    _dict_lock = threading.Lock()

    _pending_requests: dict[str, PendingReq] = {}
    _responses: dict[str, dict] = {}
    _stderr_thread: threading.Thread | None = None

    @classmethod
    def _read_ready_sock_name(
        cls, proc: subprocess.Popen, fallback_name: str, timeout: float = 3.0
    ) -> str:
        """Reads the first line of stdout from crs_engine as the name of an abstract socket"""
        if proc.stdout is None:
            return fallback_name

        fd = proc.stdout.fileno()
        end_time = time.monotonic() + timeout
        buf = ""

        try:
            while time.monotonic() < end_time:
                if proc.poll() is not None:
                    break
                remaining = max(0.01, end_time - time.monotonic())
                ready, _, _ = select.select([fd], [], [], min(0.1, remaining))
                if not ready:
                    continue
                chunk = os.read(fd, 1024)
                if not chunk:
                    break
                buf += chunk.decode("utf-8", errors="replace")
                if "\n" in buf:
                    line = buf.split("\n", 1)[0].strip()
                    if line and "\x00" not in line:
                        return line
                    break
        finally:
            try:
                proc.stdout.close()
            except OSError:
                pass

        return fallback_name

    @classmethod
    def _connect_abstract_uds(
        cls, sock_name: str, timeout: float = 5.0
    ) -> socket.socket:
        uds_addr = "\x00" + sock_name
        end_time = time.monotonic() + timeout
        last_err = None

        while time.monotonic() < end_time:
            s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
            try:
                s.settimeout(1.0)
                s.connect(uds_addr)
                s.settimeout(None)
                return s
            except OSError as e:
                last_err = e
                s.close()
                time.sleep(0.02)

        raise ConnectionError(
            f"Failed to connect abstract UDS '{sock_name}': {last_err}"
        )

    @classmethod
    def _close_slot(cls, slot: _UDSConnSlot):
        slot.healthy = False
        try:
            slot.sock.shutdown(socket.SHUT_RDWR)
        except OSError:
            pass
        try:
            slot.sock.close()
        except OSError:
            pass

    @classmethod
    def _cleanup_runtime_locked(cls):
        """Cleaning up socket pools and local state"""
        with cls._pool_lock:
            slots = list(cls._pool)
            cls._pool.clear()
            cls._rr_index = 0

        for slot in slots:
            cls._close_slot(slot)

        cls._process = None
        cls._sock_name = None
        pid.reap_zombie()

    @classmethod
    def _create_slot(
        cls, slot_id: int, sock_name: str, my_proc: subprocess.Popen
    ) -> _UDSConnSlot:
        sock = cls._connect_abstract_uds(sock_name, timeout=3.0)
        slot = _UDSConnSlot(slot_id=slot_id, sock=sock, healthy=True)
        reader = threading.Thread(
            target=cls._uds_reader,
            args=(my_proc, slot),
            name=f"_crs_uds_reader_{slot_id}",
            daemon=True,
        )
        slot.reader_thread = reader
        reader.start()
        return slot

    @classmethod
    def _ensure_healthy_pool(cls) -> bool:
        proc = cls._process
        sock_name = cls._sock_name
        if proc is None or proc.poll() is not None or not sock_name:
            return False

        with cls._pool_lock:
            if cls._process is not proc or proc.poll() is not None:
                return False
            unhealthy_count = sum(1 for s in cls._pool if not s.healthy)
            missing_count = max(0, POOL_SIZE - len(cls._pool))
            to_create = unhealthy_count + missing_count

        if to_create == 0:
            with cls._pool_lock:
                return any(s.healthy for s in cls._pool)

        fresh_slots: list[_UDSConnSlot] = []
        for _ in range(to_create):
            if cls._process is not proc or proc.poll() is not None:
                break
            try:
                fresh_slots.append(cls._create_slot(0, sock_name, proc))
            except Exception:
                break

        if not fresh_slots:
            with cls._pool_lock:
                return any(s.healthy for s in cls._pool)

        retired_slots: list[_UDSConnSlot] = []
        with cls._pool_lock:
            if cls._process is not proc or proc.poll() is not None:
                retired_slots.extend(fresh_slots)
                fresh_slots = []
            else:
                # Replace the slot that is still unhealthy first
                for idx, slot in enumerate(cls._pool):
                    if not slot.healthy and fresh_slots:
                        new_slot = fresh_slots.pop(0)
                        new_slot.slot_id = idx
                        cls._pool[idx] = new_slot
                        retired_slots.append(slot)

                # Add new slots if the pool size is still less than POOL_SIZE
                while len(cls._pool) < POOL_SIZE and fresh_slots:
                    new_slot = fresh_slots.pop(0)
                    new_slot.slot_id = len(cls._pool)
                    cls._pool.append(new_slot)

                # Remaining unused slots are closed
                retired_slots.extend(fresh_slots)

            healthy_exists = any(s.healthy for s in cls._pool)

        for old_slot in retired_slots:
            cls._close_slot(old_slot)

        return healthy_exists

    @classmethod
    def _turn_on_process(cls) -> bool:
        if (
            cls._process is not None
            and cls._process.poll() is None
            and cls._ensure_healthy_pool()
        ):
            return True

        with cls._init_lock:
            if (
                cls._process is not None
                and cls._process.poll() is None
                and cls._ensure_healthy_pool()
            ):
                return True

            cls._cleanup_runtime_locked()

            binary_path = call_bin("crs_engine")
            if (
                not binary_path
                or not os.path.isfile(binary_path)
                or not os.access(binary_path, os.X_OK)
            ):
                smf.printf(
                    f"[!]{CC.YELLOW} Binary not found or not executable =>{CC.RESET}",
                    binary_path,
                )
                smf.printd(
                    "Binary missing or not executable", binary_path, level="WARN"
                )
                return False

            desired_sock_name = f"crs_engine_{os.getpid()}_{uuid.uuid4().hex[:6]}"

            proc = subprocess.Popen(
                [binary_path, "--sock-name", desired_sock_name],
                stdin=subprocess.DEVNULL,
                stdout=subprocess.PIPE,
                stderr=subprocess.PIPE,
                bufsize=0,
            )
            cls._process = proc
            pid.prepare("crs_engine", proc.pid)

            ready_sock_name = cls._read_ready_sock_name(
                proc, fallback_name=desired_sock_name, timeout=3.0
            )
            cls._sock_name = ready_sock_name

            try:
                slots: list[_UDSConnSlot] = []
                for idx in range(POOL_SIZE):
                    slots.append(cls._create_slot(idx, ready_sock_name, proc))
            except Exception as e:
                smf.printd("Failed initializing crs_engine UDS pool", e, level="ERROR")
                cls._cleanup_runtime_locked()
                return False

            with cls._pool_lock:
                cls._pool = slots
                cls._rr_index = 0

            if cls._stderr_thread is None or not cls._stderr_thread.is_alive():
                cls._stderr_thread = threading.Thread(
                    target=cls._stderr_reader,
                    args=(proc,),
                    name="_crs_stderr",
                    daemon=True,
                )
                cls._stderr_thread.start()

            return True

    @classmethod
    def _pick_slot(cls) -> _UDSConnSlot | None:
        with cls._pool_lock:
            if not cls._pool:
                return None
            n = len(cls._pool)
            for offset in range(n):
                idx = (cls._rr_index + offset) % n
                candidate = cls._pool[idx]
                if candidate.healthy:
                    cls._rr_index = (idx + 1) % n
                    return candidate
            return None

    @classmethod
    def _uds_reader(cls, my_proc: subprocess.Popen, slot: _UDSConnSlot):
        unpacker = msgpack.Unpacker(raw=False, max_buffer_size=64 * 1024 * 1024)
        try:
            while my_proc.poll() is None and slot.healthy:
                chunk = slot.sock.recv(65536)
                if not chunk:
                    break

                unpacker.feed(chunk)
                for res_dict in unpacker:
                    if not isinstance(res_dict, dict):
                        continue

                    msg_id = res_dict.get("msg_id")
                    smf.printd("Response Dict CRS", res_dict, level="DEBUG")

                    if isinstance(msg_id, str) and msg_id:
                        with cls._dict_lock:
                            if msg_id in cls._pending_requests:
                                cls._responses[msg_id] = res_dict
                                cls._pending_requests[msg_id]["event"].set()
        except (
            OSError,
            msgpack.exceptions.UnpackValueError,
            msgpack.exceptions.ExtraData,
        ):
            pass
        except Exception as e:
            smf.printd(f"Error in CRS UDS reader slot {slot.slot_id}", e, level="ERROR")
        finally:
            cls._close_slot(slot)
            if my_proc.poll() is not None:
                with cls._init_lock:
                    if cls._process is my_proc:
                        cls._process = None
            with cls._dict_lock:
                for entry in cls._pending_requests.values():
                    if entry["slot_id"] == slot.slot_id:
                        entry["closed"] = True
                        entry["event"].set()

    @classmethod
    def _stderr_reader(cls, my_proc: subprocess.Popen):
        try:
            while my_proc.poll() is None and my_proc.stderr is not None:
                line = my_proc.stderr.readline()
                if not line:
                    break
                line_str = line.decode("utf-8", errors="replace").strip()
                if line_str:
                    smf.printd("CRS Engine STDERR", line_str, level="WARN")
        except (OSError, ValueError):
            pass
        finally:
            if my_proc.stderr is not None:
                try:
                    my_proc.stderr.close()
                except OSError:
                    pass
            with cls._init_lock:
                if cls._process is my_proc:
                    cls._process = None

    @classmethod
    def send_data(cls, data: dict) -> tuple[dict, dict]:
        if not cls._turn_on_process():
            return {"status": "ERROR", "message": "Engine binary not running"}, {}

        slot = cls._pick_slot()
        if slot is None or not slot.healthy:
            cls._ensure_healthy_pool()
            slot = cls._pick_slot()
        if slot is None:
            return {
                "status": "ERROR",
                "message": "No healthy UDS connection in pool",
            }, {}

        msg_id = uuid.uuid4().hex
        req_payload = dict(data)
        req_payload["msg_id"] = msg_id

        raw_timeout = req_payload.get("timeout", None)
        if (
            isinstance(raw_timeout, (int, float))
            and not isinstance(raw_timeout, bool)
            and raw_timeout > 0
        ):
            req_timeout: float | None = float(raw_timeout) + 2.0
        else:
            req_timeout = 60.0

        event = threading.Event()
        pending_entry = {
            "event": event,
            "slot_id": slot.slot_id,
            "closed": False,
        }
        with cls._dict_lock:
            cls._pending_requests[msg_id] = pending_entry

        try:
            smf.printd("Data dict send data", req_payload, level="DEBUG")
            packed: bytes = msgpack.packb(req_payload, use_bin_type=True)

            try:
                with slot.write_lock:
                    if not slot.healthy:
                        raise OSError("Selected pool slot is unhealthy")
                    slot.sock.sendall(packed)
            except (BrokenPipeError, ConnectionResetError, OSError):
                cls._close_slot(slot)
                cls._ensure_healthy_pool()
                return {
                    "status": "BROKEN",
                    "message": f"Write IPC experienced BrokenPipe on slot {slot.slot_id}",
                }, {}

            wait_interval = 0.2
            elapsed = 0.0

            while True:
                # Wait for the event first
                if event.wait(timeout=wait_interval) or event.is_set():
                    break

                # Check the latest engine process status
                current_proc = cls._process
                if current_proc is None or current_proc.poll() is not None:
                    return {
                        "status": "ERROR",
                        "message": "Engine crashed or restarted while waiting for response",
                    }, {}

                # Count elapsed and check timeout
                if req_timeout is not None:
                    elapsed += wait_interval
                    if elapsed >= req_timeout:
                        return {
                            "status": "TIMEOUT",
                            "message": f"IPC Timeout ({req_timeout:.1f}s)",
                        }, {}

            with cls._dict_lock:
                entry = cls._pending_requests.get(msg_id)
                was_closed = bool(entry and entry["closed"])
                res_dict = cls._responses.pop(
                    msg_id,
                    {"status": "ERROR", "message": "Response lost or engine died"},
                )
            if was_closed:
                smf.printd(
                    f"pending request {msg_id}",
                    f"UDS slot ({entry["slot_id"]}) closed:{entry["closed"]}, while waiting for response",
                    level="WARN",
                )
                return {}, {}

            return res_dict, {}
        except (BrokenPipeError, ConnectionResetError, OSError):
            cls._close_slot(slot)
            cls._ensure_healthy_pool()
            return {
                "status": "BROKEN",
                "message": f"(CRSD.send) experienced BrokenPipe on slot {slot.slot_id}",
            }, {}
        except Exception as e:
            smf.printd("Error send IPC CRS", e, level="ERROR")
            return {"status": "ERROR", "message": str(e)}, {}
        finally:
            with cls._dict_lock:
                cls._pending_requests.pop(msg_id, None)
                cls._responses.pop(msg_id, None)
