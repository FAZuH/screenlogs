from enum import Enum, auto
import sys


class Platform(Enum):
    LINUX = auto()
    MACOS = auto()
    WINDOWS = auto()

    @staticmethod
    def get() -> "Platform":
        match sys.platform:
            case "linux":
                return Platform.LINUX
            case "darwin":
                return Platform.MACOS
            case "win32":
                return Platform.WINDOWS
            case _:
                raise RuntimeError(f"unsupported platform: {sys.platform}")
