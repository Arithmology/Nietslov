#include "marks.hpp"
// Counterfactual rate experiment on snapshots. For each allowed y->x,
// find every third site z whose total incoming rate to y increases.
// Other types are unchanged, so differencing only the affected type is exact.
struct Rates:Marks{
    using Marks::Marks;
    int rate(int i,int j,int h,int from,int to)const{
        if(!from||to==2||(a[i][j]&&a[i][j]!=-h))return 0;
        return (from==2?m:1)*(to==0?m:1);
    }
    void measure(int trial,int epoch)const{
        cout<<trial<<" "<<epoch<<" ";
        int channels=0;
        for(int x=0;x<n;x++)for(int y=0;y<n;y++){
            int set=0;
            if(x!=y)for(int h=1;h<=q;h++){
                if(!rate(y,x,h,b[y][h],b[x][h]))continue;
                channels++;
                for(int z=0;z<n;z++)if(z!=x&&z!=y){
                    int old=rate(z,y,h,b[z][h],b[y][h]);
                    int after=rate(z,y,h,b[z][h],b[y][h]-1);
                    if(after>old)set|=1<<z;
                }
            }
            cout<<(set&(set-1)?'!':char('0'+(set?__builtin_ctz(set):x)));
        }
        cout<<" "<<channels;
        for(int x=0;x<n;x++)for(int y=x+1;y<n;y++)cout<<" "<<a[x][y];
        cout<<"\n";
    }
};
int main(int argc,char**argv){
    if(argc!=4)return 1;
    int m=stoi(argv[1]),runs=stoi(argv[2]),steps=stoi(argv[3]);
    if(m<1||m>1024||runs<1||steps<400||steps%400)return 2;
    for(int s=0;s<runs;s++){
        Rates f(256,m,619720000000ULL+10000ULL*m+s);
        for(int i=0;i<steps;i++){
            int candidate=f.race();
            if(i>=steps/2&&i%200==0)f.measure(s,i);
            int y=candidate%5;candidate/=5;
            int x=candidate/256,h=candidate%256+1;if(y>=x)y++;
            f.send(x,y,h);
        }
    }
}
