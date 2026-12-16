#include "flux.hpp"
int main(int argc,char**argv){
    if(argc!=5)return 1;
    int n=stoi(argv[1]),q=stoi(argv[2]),runs=stoi(argv[3]),steps=stoi(argv[4]);
    if((n!=6&&n!=7)||q<1||runs<1||steps<2)return 2;
    const int goal=n==6?4:7;
    for(int s=0;s<runs;s++){
        uint64_t seed=2026121600000000ULL+1000000000ULL*n+100000ULL*q+s;
        Flux f(n,q,seed);
        vector<int> counts(q+1);
        int k=0,hit=0,span=0,firstspan=0,episodes=0,balanced=0,withlaw=0,last=0;
        bool firstended=false;string snapshot;
        for(int i=1;i<=steps;i++){
            int d=f.attempt();
            if(d){
                int &u=counts[f.c];
                if(!u)k++;
                u+=d;assert(u>=0);
                if(!u)k--;
            }
            bool closed=(f.head<0);
            bool law=(closed?k==goal:(n==6&&k==goal+1&&counts[f.c]==1));
            if(law){
                if(!span)++episodes;
                span++;
                if(!hit){
                    hit=i;assert(closed);
                    if(!s){
                        for(int x=0;x<n;x++)for(int y=x+1;y<n;y++)
                            snapshot+=" "+to_string(f.a[x][y]);
                    }
                }
            }else if(span){
                if(!firstended){firstspan=span;firstended=true;}
                span=0;
            }
            if(i>steps/2){balanced+=closed;withlaw+=law;}
            last=law;
        }
        if(!firstended)firstspan=span;
        cout<<s<<" "<<hit<<" "<<firstspan<<" "<<firstended<<" "<<episodes<<" "<<balanced<<" "<<withlaw<<" "<<last<<snapshot<<"\n";
    }
}
