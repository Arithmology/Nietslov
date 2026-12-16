#pragma once
// Each admissible marked transfer and its reverse have the same rate.
// A half-full bin has m marks. The counts form an exact Markov projection.
#include "flux.hpp"
#include <utility>
struct Marks:Flux {
    int m,b[6][1025],ix[6][1025]={},len=0;
    pair<int,int> list[32];
    Marks(int q,int M,uint64_t seed):Flux(6,q,seed),m(M){
        for(int x=0;x<n;x++)for(int h=1;h<=q;h++)b[x][h]=1;
    }
    void adjust(int x,int h,int delta){
        if(b[x][h]!=1){
            int i=ix[x][h];list[i]=list[--len];
            auto [u,v]=list[i];ix[u][v]=i;
        }
        b[x][h]+=delta;
        if(b[x][h]!=1){ix[x][h]=len;list[len++]={x,h};}
        assert(len<=30&&b[x][h]>=0&&b[x][h]<=2);
    }
    void send(int x,int y,int h){
        if(!b[x][h]||b[y][h]==2)return;
        if(a[x][y]&&a[x][y]!=-h)return;
        a[x][y]+=h;a[y][x]-=h;
        adjust(x,h,-1);adjust(y,h,1);
    }
    // Constant baseline clocks add 1 to all moves. Extra clocks for each
    // nonsingle bin add m-1 for 2->1 and 1->0. Each matching full/empty
    // pair adds m^2-1 for 2->0. Failed proposals are harmless self-loops.
    int race(){
        const int base=n*q*(n-1);
        for(;;){
            int src[45],dst[45],hue[45],num=0;
            for(int i=0;i<len;i++){
                auto [x,h]=list[i];if(b[x][h]!=2)continue;
                for(int y=0;y<n;y++)if(b[y][h]==0&&(!a[x][y]||a[x][y]==-h)){
                    src[num]=x;dst[num]=y;hue[num++]=h;
                }
            }
            int bonus=len*(n-1)*(m-1);
            int k=draw(base+bonus+num*(m*m-1));
            if(k<base)return k;
            k-=base;
            if(k<bonus){
                k/=m-1;
                auto [x,h]=list[k/(n-1)];int y=k%(n-1);if(y>=x)y++;
                if(b[y][h]!=1)continue;
                if(b[x][h]==2)send(x,y,h);else send(y,x,h);
            }else{
                int i=(k-bonus)/(m*m-1);
                send(src[i],dst[i],hue[i]);
            }
        }
    }
};
