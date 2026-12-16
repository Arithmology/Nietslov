#pragma once
// Unit resources on unordered links. No operation, cycle length or record
// count enters the physical update. All statistics are kept downstream.
#include <cstdint>
#include <random>
#include <iostream>
#include <vector>
#include <cassert>
#include <string>
using namespace std;

struct Flux {
    int n,q,a[7][7]={},c=0,start=-1,head=-1;
    mt19937_64 rng;
    Flux(int N,int Q,uint64_t seed):n(N),q(Q),rng(seed){}
    int draw(uint64_t bound){
        uint64_t r;do{r=rng();}while(r<(-bound)%bound);
        return int(r%bound);
    }
    int attempt(){
        if(head<0){c=1+draw(q);head=start=draw(n);}
        int x=head,y=draw(n-1);if(y>=x)y++;
        int delta=0;
        if(!a[x][y])delta=1;
        else if(a[x][y]==-c)delta=-1;
        if(delta){
            a[x][y]+=c;a[y][x]-=c;head=y;
        }
        if(head==start)head=-1;
        return delta;
    }
};

