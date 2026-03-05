#include <stdio.h>
#include <unistd.h>

void rust_init(void);
void rust_poll(void);

int main(void) {
    printf("starting embassy executor from C\n");
    rust_init();

    for (;;) {
        rust_poll();
        usleep(10000);
    }
}
