//
// driver for qemu's virtio disk device.
// uses qemu's mmio interface to virtio.
//
// qemu ... -drive file=fs.img,if=none,format=raw,id=x0 -device virtio-blk-device,drive=x0,bus=virtio-mmio-bus.0
//

#include "types.h"
#include "riscv.h"
#include "defs.h"
#include "param.h"
#include "memlayout.h"
#include "spinlock.h"
#include "sleeplock.h"
#include "fs.h"
#include "buf.h"

extern void r_virtio_disk_init(void);
extern void r_virtio_disk_rw(struct buf *b, int write);
extern void r_virtio_disk_intr(void);

void
virtio_disk_init(void)
{
  // r_virtio_disk_init();
  c_virtio_disk_init();
}


void
virtio_disk_rw(struct buf *b, int write)
{
  // r_virtio_disk_rw(b, write);
  c_virtio_disk_rw(b, write);
}

void
virtio_disk_intr()
{
  // r_virtio_disk_intr();
  c_virtio_disk_intr();
}
