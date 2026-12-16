#include "flux.hpp"
#include <algorithm>
int main(int argc,char**argv){
    if(argc!=6)return 1;
    int n=stoi(argv[1]),q=stoi(argv[2]),runs=stoi(argv[3]),steps=stoi(argv[4]),damage=stoi(argv[5]);
    if((n!=6&&n!=7)||q<7||runs<1||steps<2||damage<1||damage>2)return 2;
    const int goal=n==6?4:7;
    int old[7][7]={};
    for(int x=0;x<n;x++)for(int y=x+1;y<n;y++){
        cin>>old[x][y];old[y][x]=-old[x][y];
    }
    for(int s=0;s<runs;s++){
        uint64_t seed=7606121600000000ULL+1000000000ULL*n+100000ULL*q+damage*10000ULL+s;
        Flux f(n,q,seed);
        vector<int> erase={1+f.draw(goal)};
        if(damage==2){int z=1+f.draw(goal-1);if(z>=erase[0])z++;erase.push_back(z);}
        for(int x=0;x<n;x++)for(int y=0;y<n;y++){
            int v=old[x][y];
            if(find(erase.begin(),erase.end(),abs(v))==erase.end())f.a[x][y]=v;
        }
        vector<int> counts(q+1);
        for(int x=0;x<n;x++)for(int y=0;y<n;y++)if(f.a[x][y]>0)counts[f.a[x][y]]++;
        int k=goal-damage,hit=0,geometry=0,direction=0,tag=0;
        for(int i=1;i<=steps;i++){
            int d=f.attempt();
            if(d){
                int &u=counts[f.c];
                if(!u)k++;
                u+=d;assert(u>=0);
                if(!u)k--;
            }
            if(f.head<0&&k==goal){
                hit=i;
                for(int c=1;c<=goal;c++){
                    int matches=0,positive=0,unchanged=0;
                    for(int x=0;x<n;x++)for(int y=0;y<n;y++)if(old[x][y]==c){
                        int v=f.a[x][y];if(v>0)positive++;
                        if(v==c)unchanged++;
                        for(int z=0;z<n;z++)if(old[y][z]==c&&v&&v==f.a[y][z])matches++;
                    }
                    if(matches==3)geometry++;
                    if(positive==3&&matches==3)direction++;
                    if(unchanged==3)tag++;
                }
                break;
            }
        }
        cout<<hit<<" "<<geometry<<" "<<direction<<" "<<tag;
        for(int v:erase)cout<<" "<<v;
        cout<<"\n";
    }
}
