"""LunaLabs agent-sandbox: filesystem/network isolation policy engine.

Clean-room implementation. Design informed by publicly documented isolation
approaches (see docs/design.md); no upstream source code is copied.
"""

from __future__ import annotations

import glob as _glob
import os
from dataclasses import dataclass, field
from pathlib import Path, PurePosixPath
from typing import Iterable, Sequence

MAX_GLOB_MATCHES = 8192

# Platform root ("/" on POSIX, "C:\\" on Windows). The generated argv always
# uses POSIX spellings because the target runtime is Linux.
PLATFORM_ROOT = Path(os.path.abspath(os.sep))

# Default roots exposed read-only. Deliberately conservative: the caller must
# opt in to anything writable.
DEFAULT_READ_ONLY_ROOTS = ("/",)

# Metadata paths that leak host information even inside a writable root.
METADATA_MASKS = ("/proc",)
DAEMON_SOCKET_MASKS = ("/run",)


class PolicyError(ValueError):
    """Raised when a sandbox policy is internally inconsistent."""


@dataclass(frozen=True)
class NetworkMode:
    full_access: bool = False
    isolated: bool = True


@dataclass(frozen=True)
class FileSystemPolicy:
    writable_roots: tuple[Path, ...] = ()
    read_only_roots: tuple[Path, ...] = DEFAULT_READ_ONLY_ROOTS
    unreadable_globs: tuple[str, ...] = ()
    protected_create_targets: tuple[str, ...] = ()

    def __post_init__(self) -> None:
        for raw in self.writable_roots:
            # Absolute in the host spelling ("/" on Linux, "C:\\..." on Windows)
            # or in POSIX spelling. The generated argv is for Linux; accepting
            # host spellings keeps the unit tests runnable on Windows.
            if not (str(raw).startswith("/") or os.path.isabs(str(raw))):
                raise PolicyError(f"writable root must be absolute: {raw}")
        object.__setattr__(self, "writable_roots",
                           tuple(PurePosixPath(p) for p in self.writable_roots))
        object.__setattr__(self, "read_only_roots",
                           tuple(PurePosixPath(p) for p in self.read_only_roots))

    def has_full_disk_write_access(self) -> bool:
        return any(str(r) == "/" for r in self.writable_roots)

    def has_full_network_access(self, mode: NetworkMode) -> bool:
        return mode.full_access and not mode.isolated


@dataclass
class WrappedCommand:
    argv: list[str] = field(default_factory=list)
    wrapped: bool = False
    network_isolated: bool = False
    masked_paths: list[Path] = field(default_factory=list)
    notes: list[str] = field(default_factory=list)


def is_within_allowed_write_paths(path, allowed: Iterable) -> bool:
    """True when `path` is inside one of the writable roots."""
    target = str(path).replace("\\", "/")
    for root in allowed:
        root_s = str(root).replace("\\", "/")
        if target == root_s or target.startswith(root_s.rstrip("/") + "/"):
            return True
    return False


def escapes_via_symlink(path: Path) -> bool:
    """True when following `path` leaves the directory that contains it.

    LunaLabs must not let an agent write outside its work tree through a
    symlink it created itself.
    """
    path = Path(path)
    if not path.exists():
        return False
    parent = path.parent
    if not parent.exists():
        return False
    return os.path.realpath(path) != os.path.normpath(path) and \
        os.path.dirname(os.path.realpath(path)) != os.path.normpath(parent)


def expand_unreadable_globs(patterns: Sequence[str], cwd: Path) -> list[Path]:
    """Resolve 'unreadable' glob patterns to concrete paths.

    A glob cannot be masked by a bind mount: it must first be expanded.
    """
    matches: list[Path] = []
    seen: set[Path] = set()
    for pattern in patterns:
        absolute = pattern if os.path.isabs(pattern) else os.path.join(str(cwd), pattern)
        for hit in _glob.glob(absolute, recursive=True):
            p = Path(hit)
            if p not in seen:
                seen.add(p)
                matches.append(p)
            if len(matches) >= MAX_GLOB_MATCHES:
                return sorted(matches)
    return sorted(matches)


def _mask_file(path, argv: list[str]) -> None:
    argv.extend(["--ro-bind", "/projects/software/null", str(path)])


def _mask_dir(path, argv: list[str]) -> None:
    argv.extend(["--tmpfs", str(path)])


def mask_unreadable(paths: Iterable, argv: list[str]) -> int:
    """Append bind masks that make the given paths unreadable."""
    count = 0
    for path in paths:
        if Path(str(path)).is_dir():
            _mask_dir(path, argv)
        else:
            _mask_file(path, argv)
        count += 1
    return count


def build_bwrap_argv(
    command: Sequence[str],
    policy: FileSystemPolicy,
    cwd: Path,
    mode: NetworkMode | None = None,
) -> WrappedCommand:
    """Build the wrapped command for `command` under `policy`.

    Order of decisions (fail-closed):
      1. full disk write + full network  -> no wrapping at all
      2. full disk write + network isolated -> wrap for the network only
      3. everything else -> wrap the filesystem too
    """
    mode = mode or NetworkMode()
    cwd = Path(cwd)
    result = WrappedCommand()

    unreadable = expand_unreadable_globs(policy.unreadable_globs, cwd)
    result.masked_paths = unreadable

    if policy.has_full_disk_write_access() and not unreadable:
        if mode.full_access and not mode.isolated:
            result.argv = list(command)
            result.notes.append("passthrough: full write + full network")
            return result
        # network isolation only
        argv = ["bwrap", "--dev", "/dev", "--proc", "/proc"]
        if mode.isolated:
            argv.append("--unshare-net")
        argv.extend(["--", *command])
        result.argv = argv
        result.wrapped = True
        result.network_isolated = mode.isolated
        result.notes.append("network-only isolation (full disk write)")
        return result

    argv: list[str] = ["bwrap", "--dev", "/dev", "--proc", "/proc"]
    argv.extend(["--ro-bind", "/", "/"])

    for root in policy.writable_roots:
        if policy.has_full_disk_write_access():
            continue
        argv.extend(["--bind", str(root), str(root)])

    for pattern in policy.protected_create_targets:
        target = pattern if os.path.isabs(pattern) else str(cwd / pattern)
        _mask_dir(Path(target), argv)

    mask_unreadable(unreadable, argv)

    for meta in METADATA_MASKS:
        argv.extend(["--ro-bind", str(meta), str(meta)])
    for sock in DAEMON_SOCKET_MASKS:
        if Path(sock).exists():
            _mask_dir(Path(sock), argv)

    if mode.isolated:
        argv.append("--unshare-net")
    argv.extend(["--chdir", str(cwd)])
    argv.extend(["--", *command])

    result.argv = argv
    result.wrapped = True
    result.network_isolated = mode.isolated
    result.notes.append("filesystem + network isolation")
    return result
