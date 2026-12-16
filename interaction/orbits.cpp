// Exhaust recurrent motions of two identical synchronous finite systems.
// States are named in order of appearance. No transitions are given numerical values.
// Use a prime larger than every minor of the displacement equations.
#include <algorithm>
#include <array>
#include <cstdint>
#include <cstdlib>
#include <iostream>
using namespace std;
constexpr int P=1009;
int N,K,inv[P];
long long visited[22],leaves=0,answers=0;
struct Space {
    int m,a[7][6];
    bool equate(int x,int y,int u,int v) {
        // h(y)-h(x) = h(v)-h(u)
        int b[6],p=-1;
        for(int k=0;k<m;++k){
            b[k]=(a[y][k]-a[x][k]-a[v][k]+a[u][k]+2*P)%P;
            if(b[k])p=k;
        }
        if(p<0)return true;
        if(m==1)return false;
        int t=inv[b[p]];
        b[p]=b[--m];
        for(int j=0;j<m;++j)b[j]=(b[j]*t)%P;
        for(int i=1;i<N;++i){
            int z=a[i][p];a[i][p]=a[i][m];
            if(z)for(int j=0;j<m;++j)a[i][j]=(a[i][j]+(P-z)*b[j])%P;
            for(int j=0;j<i;++j){
                int k=0;
                while(k<m && a[i][k]==a[j][k])++k;
                if(k==m)return false;
            }
        }
        return true;
    }
};
struct Edge{int x,y;};
Edge pairs_[22], first_[7];
bool used[7][7];
bool canonical(){
    // Identify rotations of the full orbit, including the swap at shift K.
    for(int u=1;u<2*K;++u){
        int next=0,names[7];fill_n(names,N,-1);
        for(int j=0;j<K;++j){
            int t=(j+u)%(2*K);
            Edge e=pairs_[t%K];
            if(t>=K)swap(e.x,e.y);
            int &x=names[e.x],&y=names[e.y];
            if(x<0)x=next++;
            if(y<0)y=next++;
            if(x!=pairs_[j].x){if(x<pairs_[j].x)return false;break;}
            if(y!=pairs_[j].y){if(y<pairs_[j].y)return false;break;}
        }
    }
    return true;
}
bool clash(int s,int x,int y){
    Edge e=first_[s];
    if(e.x<0)return false;
    return (e.x==e.y)!=(x==y)||e.y==y||(e.x==y && e.y==x);
}
void step(int d,int count,const Space& h){
    ++visited[d];
    if(count+2*(K-d)<N)return;
    const auto [x,y]=pairs_[d-1];
    Edge px=first_[y],py=first_[x];
    for(int i=0;i<min(N,count+1);++i){
        if((d==K && i!=1)||clash(y,x,i))continue;
        int hi=max(count,i+1);
        for(int j=0;j<min(N,hi+1);++j){
            if(i==j || (d==K ? j!=0 : used[i][j]) || clash(x,y,j))continue;
            Space g=h;
            if(px.x>=0 && !g.equate(x,i,px.x,px.y))continue;
            if(py.x>=0 && !g.equate(y,j,py.x,py.y))continue;
            if(d==K){
                ++leaves;
                if(count==N && canonical()){
                    ++answers;
                    cout<<g.m<<" ";
                    for(int t=0;t<K;++t)cout<<pairs_[t].x<<pairs_[t].y;
                    cout<<'\n';
                }
                continue;
            }
            if(px.x<0)first_[y]={x,i};
            if(py.x<0)first_[x]={y,j};
            pairs_[d]={i,j};used[i][j]=used[j][i]=true;
            step(d+1,max(hi,j+1),g);
            used[i][j]=used[j][i]=false;
            first_[x]=py;first_[y]=px;
        }
    }
}
int main(int argc,char **argv){
    if(argc!=3)return 1;
    N=atoi(argv[1]);K=atoi(argv[2]);
    if(N<2 || N>7 || K<1 || K>N*(N-1)/2)return 2;
    inv[1]=1;
    for(int i=2;i<P;++i)inv[i]=P-(P/i)*inv[P%i]%P;
    Space h{};h.m=N-1;
    for(int i=1;i<N;++i)h.a[i][i-1]=1;
    fill_n(first_,N,Edge{-1,-1});
    pairs_[0]={0,1};used[0][1]=used[1][0]=true;
    step(1,2,h);
    cerr<<N<<" "<<K<<" leaves "<<leaves<<" unique "<<answers<<" calls";
    for(int i=1;i<=K;++i)cerr<<" "<<visited[i];
    cerr<<"\n";
}
