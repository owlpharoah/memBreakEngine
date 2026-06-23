#include <stdio.h>
#include <stdlib.h>
#include <sys/types.h>
#include <unistd.h>


int main(){
    pid_t process = getpid(); // we'll use this to get the process ID
    printf("%d\n",process); // we'll use this to verify the engines working
    int real_money = 0;
    printf("Counter Address: %p\n",(void *)&real_money);
    while(1){
        sleep(5);
        real_money++;
        printf("bank balance: %d\n",real_money);
    }
    return 0;
}
