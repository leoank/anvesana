"""Make a directory whose new files btrfs neither compresses nor checksums (chattr +C), so that
O_DIRECT reaches the SSD. The disk benchmark repeats one 4 KiB block, which zstd shrinks to nothing."""
import array, fcntl, os, sys

GETFLAGS, SETFLAGS, NOCOW = 0x80086601, 0x40086602, 0x00800000
os.makedirs(sys.argv[1], exist_ok=True)
fd = os.open(sys.argv[1], os.O_RDONLY)
flags = array.array("l", [0])
fcntl.ioctl(fd, GETFLAGS, flags, True)
flags[0] |= NOCOW
fcntl.ioctl(fd, SETFLAGS, flags, True)
fcntl.ioctl(fd, GETFLAGS, flags, True)
sys.exit(0 if flags[0] & NOCOW else "could not turn copy-on-write off")
