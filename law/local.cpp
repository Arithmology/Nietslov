// Independent site/type attempts. The rate for a bin holding two units
// is d times the baseline rate. No closure test or identity of an origin.
#include "flux.hpp"
#include <utility>
struct Local:Flux{
    int d,b[6][1025],I[6][1025]={},extra=0;
    pair<int,int> list[16];
    Local(int q,int D,uint64_t seed):Flux(6,q,seed),d(D){
        for(int x=0;x<n;x++)for(int h=1;h<=q;h++)b[x][h]=1;
    }
    void adjust(int x,int h,int delta){
        if(b[x][h]==2){
            int i=I[x][h];list[i]=list[--extra];
            auto [u,v]=list[i];I[u][v]=i;
        }
        b[x][h]+=delta;
        if(b[x][h]==2){I[x][h]=extra;list[extra++]={x,h};}
        assert(extra<=15&&b[x][h]>=0&&b[x][h]<=2);
    }
    // Race surplus clocks until a baseline clock wins.
    // Sample just before the winning baseline attempt. Its total rate
    // is constant. The race is a simulation convenience only.
    int race(){
        for(;;){
            int i=draw(n*q+extra*(d-1));
            if(i<n*q)return i;
            auto [x,h]=list[(i-n*q)/(d-1)];send(x,h);
        }
    }
    void send(int x,int h){
        int y=draw(n-1);if(y>=x)y++;
        if(!b[x][h]||b[y][h]==2)return;
        if(a[x][y]&&a[x][y]!=-h)return;
        a[x][y]+=h;a[y][x]-=h;
        adjust(x,h,-1);adjust(y,h,1);
    }
    // Pure diagnostic. Match disjoint directed triangles on four types.
    bool law(){
        int seen[4]={},total=0;
        for(int x=0;x<n;x++)for(int y=x+1;y<n;y++)if(a[x][y]){
            int h=abs(a[x][y]);
            int u=a[x][y]>0?x:y,v=a[x][y]>0?y:x;
            if(b[u][h]!=1||b[v][h]!=1)continue;
            for(int w=x+1;w<n;w++)if(w!=y&&a[v][w]==h&&a[w][u]==h){
                if(y>w)continue;
                for(int i=0;i<total;i++)if(seen[i]==h)return false;
                seen[total++]=h;
            }
        }
        if(total!=4)return false;
        for(int x=0;x<n;x++)for(int i=0;i<4;i++)if(b[x][seen[i]]!=1)return false;
        return true;
    }
};
int main(int argc,char**argv){
    if(argc!=5)return 1;
    int q=stoi(argv[1]),d=stoi(argv[2]),runs=stoi(argv[3]),steps=stoi(argv[4]);
    if(q<4||q>1024||d<1||d>1000000||runs<2||steps<2)return 2;
    for(int s=0;s<runs;s++){
        Local f(q,d,999000000000ULL+10000000ULL*q+1000ULL*d+s);
        int hit=0,late=0,neutral=0,span=0,life=0,censored=0;
        bool active=false;string snap;
        for(int i=0;i<=steps;i++){
            int candidate=f.race();
            // Report the same test on every baseline epoch.
            active=f.law();
            if(i>steps/2){late+=active;neutral+=!f.extra;}
            if(active){
                if(!hit){
                    hit=i;
                    if(!s)for(int x=0;x<6;x++)for(int y=x+1;y<6;y++)snap+=" "+to_string(f.a[x][y]);
                }
                span++;
            }else if(span){if(!life)life=span;span=0;}
            if(i<steps)f.send(candidate/q,1+candidate%q);
        }
        if(!life&&span){censored=1;life=span;}
        cout<<s<<" "<<hit<<" "<<late<<" "<<neutral<<" "<<active<<" "<<life<<" "<<censored<<snap<<"\n";
    }
}
