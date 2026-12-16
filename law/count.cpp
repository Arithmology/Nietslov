// Count all six- and seven-site flow states by occupied links and names used.
// Edge indices for edges not touching site 0 come first. Conservation then
// determines every edge touching 0, for any single type of current.
#include <cstdint>
#include <vector>
#include <algorithm>
#include <array>
#include <iostream>
using namespace std;
using Row=array<uint64_t,8>;
int n,bits,freebits,net[8],e[21][2];
vector<int> weight;
int defect;
void orient(int i,int mask){
    if(i==freebits){
        for(int x=1;x<n;x++){
            if(abs(net[x]+(x==1?defect:0))>1)return;
            if(net[x]+(x==1?defect:0))mask|=1<<(freebits+x-1);
        }
        ++weight[mask];
        return;
    }
    int x=e[i][0],y=e[i][1];
    orient(i+1,mask);
    for(int s:{1,-1}){
        net[x]+=s;net[y]-=s;
        orient(i+1,mask|(1<<i));
        net[x]-=s;net[y]+=s;
    }
}
int main(int argc,char**argv){
    if(argc!=2)return 1;
    n=atoi(argv[1]);if(n<3||n>7)return 2;
    for(int x=1;x<n;x++)for(int y=x+1;y<n;y++){
        e[bits][0]=x;e[bits++][1]=y;
    }
    freebits=bits;bits+=n-1;
    weight.assign(1<<bits,0);orient(0,0);
    vector<Row> dp(1<<freebits);
    int low=(1<<freebits)-1;
    Row total[22]={};
    total[0][0]=dp[0][0]=1;
    // Every even support has a different low part. Subtracting an even
    // subgraph leaves an even support, so only those low bits are needed.
    for(int s=1;s<(1<<bits);s++)if(weight[s]){
        int lead=s&-s,rest=s^lead;auto &out=dp[s&low];
        for(int t=rest;;t=(t-1)&rest){
            int a=t|lead;
            if(weight[a]){
                const auto &prior=dp[(s^a)&low];
                for(int k=1;k<=bits/3;k++)out[k]+=prior[k-1]*weight[a];
            }
            if(!t)break;
        }
        for(int k=1;k<=bits/3;k++)total[__builtin_popcount(s)][k]+=out[k];
    }
    for(int m=0;m<=bits;m++)for(int k=0;k<=bits/3;k++)if(total[m][k])
        cout<<"closed "<<m<<" "<<k<<" "<<total[m][k]<<"\n";
    // One type with a unit imbalance at 0 and 1, all other types balanced.
    // The chosen type may include separate balanced components of its own.
    Row opened[22]={};
    vector<int> defectWeight(1<<bits);
    swap(weight,defectWeight);
    defect=1;orient(0,0);
    for(int t=1;t<(1<<bits);t++)if(weight[t]){
        int rest=((1<<bits)-1)^t;
        for(int s=rest;;s=(s-1)&rest){
            if(defectWeight[s]){
                int m=__builtin_popcount(s|t);
                for(int k=0;k<=bits/3;k++)
                    opened[m][k]+=weight[t]*dp[s&low][k];
            }
            if(!s)break;
        }
    }
    for(int m=1;m<=bits;m++)for(int k=0;k<=bits/3;k++)if(opened[m][k])
        cout<<"open "<<m<<" "<<k<<" "<<opened[m][k]<<"\n";
}
