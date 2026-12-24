"""hueline's own version, and the ansi2html release whose behaviour it reproduces."""

from typing import Optional, Tuple

version: str = "0.1.0"
__version__: str = version
version_tuple: Tuple[int, int, int] = (0, 1, 0)
__version_tuple__: Tuple[int, int, int] = version_tuple
commit_id: Optional[str] = None
__commit_id__: Optional[str] = commit_id

#: The ansi2html release hueline matches byte for byte; ``hueline --version`` prints it.
compat_version: str = "1.9.5"
