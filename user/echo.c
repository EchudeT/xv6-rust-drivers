#include "kernel/types.h"
#include "kernel/stat.h"
#include "user/user.h"

// extern int rust_add(int a, int b);

int
main(int argc, char *argv[])
{
  int i;

  for(i = 1; i < argc; i++){
    write(1, argv[i], strlen(argv[i]));
    if(i + 1 < argc){
      write(1, " ", 1);
    } else {
      write(1, "\n", 1);
    }
  }

  // int res = rust_add(10, 20);
  // printf("Result: %d\n", res);

  exit(0);
}
