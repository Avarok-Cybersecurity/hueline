"""``read_to_unicode``: the lines of a binary stream, each decoded as UTF-8."""

from typing import BinaryIO, List


def read_to_unicode(obj: BinaryIO) -> List[str]:
    """Read ``obj`` line by line (split on ``\\n`` only) and decode each line strictly."""
    return [line.decode("utf-8") for line in obj]
