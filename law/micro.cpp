#include "marks.hpp"
struct Measured:Marks{
    using Marks::Marks;
    // Test only for four distinct monochromatic circuits, with no side
    // branches in those colours. This test never changes the medium.
    bool law(){
        if(len>6)return false;
        int seen[4]={},total=0;
        for(int x=0;x<n;x++)for(int y=x+1;y<n;y++)if(a[x][y]){
            int h=abs(a[x][y]);
            int u=a[x][y]>0?x:y,v=a[x][y]>0?y:x;
            for(int w=y+1;w<n;w++)if(a[v][w]==h&&a[w][u]==h){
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
    int q=stoi(argv[1]),m=stoi(argv[2]),runs=stoi(argv[3]),steps=stoi(argv[4]);
    if(q<4||q>1024||m<1||m>1024||runs<2||steps<2)return 2;
    for(int s=0;s<runs;s++){
        Measured f(q,m,339700000000ULL+10000000ULL*q+1000ULL*m+s);
        int hit=0,late=0,neutral=0,span=0,life=0,censored=0;
        bool active=false;string snap;
        for(int i=0;i<=steps;i++){
            int candidate=f.race();
            active=f.law();
            if(i>steps/2){late+=active;neutral+=!f.len;}
            if(active){
                if(!hit){
                    hit=i;
                    for(int x=0;x<6;x++)for(int y=x+1;y<6;y++)snap+=" "+to_string(f.a[x][y]);
                }
                span++;
            }else if(span){if(!life)life=span;span=0;}
            if(i<steps){
                int y=candidate%5;candidate/=5;
                int x=candidate/q,h=candidate%q+1;if(y>=x)y++;
                f.send(x,y,h);
            }
        }
        if(!life&&span){censored=1;life=span;}
        cout<<s<<" "<<hit<<" "<<late<<" "<<neutral<<" "<<active<<" "<<life<<" "<<censored<<snap<<"\n";
    }
}
