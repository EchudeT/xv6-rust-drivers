//
// low-level driver for 16550a UART.
//

#include "types.h"
#include "riscv.h"
#include "defs.h"

extern int r_uartinit(void);
extern int r_uartwrite(char *buf, int n);
extern int r_uartputc_sync(int c);
extern int r_uartgetc(void);
extern int r_uartintr(void);

void
uartinit(void)
{
  r_uartinit();
}

void
uartwrite(char buf[], int n)
{
  r_uartwrite(buf, n);
}

void
uartputc_sync(int c)
{
  r_uartputc_sync(c);
}

int
uartgetc(void)
{
  return r_uartgetc();
}

void
uartintr(void)
{
  r_uartintr();
}
