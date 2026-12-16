#include "marks.hpp"
// Launch one probe for each occupied connection at fixed, unselected epochs.
// An unresolved branch or a lost link ends a single-path observation.
struct Pulse {
    int x,y,kind;
    vector<int> path;
    Pulse(int a,int b,int c):x(a),y(b),kind(c),path{a,b}{}
    void advance(Marks& world){
        if(!kind)return;
        if(world.a[x][y]!=kind){kind=0;return;}
        int next=-1;
        for(int z=0;z<6;z++)if(world.a[y][z]==kind){
            if(next!=-1){kind=0;return;}
            next=z;
        }
        if(next<0){kind=0;return;}
        x=y;y=next;path.push_back(y);
    }
};
int main(int argc,char**argv){
    if(argc!=4)return 1;
    int m=stoi(argv[1]),runs=stoi(argv[2]),steps=stoi(argv[3]);
    if(m<1||m>1024||runs<1||steps<200||steps%400)return 2;
    for(int s=0;s<runs;s++){
        Marks f(256,m,811237000000ULL+10000ULL*m+s);
        vector<Pulse> markers;
        for(int i=0;i<steps;i++){
            int candidate=f.race();
            if(i>=steps/2){
                int pos=i%200;
                if(!pos){
                    markers.clear();
                    for(int x=0;x<6;x++)for(int y=0;y<6;y++)if(f.a[x][y]>0)
                        markers.emplace_back(x,y,f.a[x][y]);
                }
                if(pos<12)for(auto &p:markers)p.advance(f);
                if(pos==11){
                    cout<<s<<" "<<i-11;
                    for(auto &p:markers){cout<<" ";for(int x:p.path)cout<<x;}
                    cout<<"\n";
                }
            }
            int y=candidate%5;candidate/=5;
            int x=candidate/256,h=candidate%256+1;if(y>=x)y++;
            f.send(x,y,h);
        }
    }
}
