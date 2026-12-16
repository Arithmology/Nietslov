// Necessary identities of local paths when every observed loop restores
// every start. No coordinates, commutativity or desired effects are inputs.
#include <cstdio>
#include <algorithm>
struct Classes{
    int p[49];
    Classes(){for(int i=0;i<49;i++)p[i]=i;}
    int get(int i){return p[i]==i?i:p[i]=get(p[i]);}
    bool join(int x,int y){
        int i=get(x),j=get(y);
        if(i==j)return false;
        p[std::max(i,j)]=std::min(i,j);return true;
    }
    int classify(const unsigned char* W){
        int first[7];std::fill_n(first,7,-1);
        for(int i=0;i<18;i++){
            int x=W[2*i],s=W[2*i+1],y=W[(2*i+2)%36],e=x*7+y;
            if(first[s]<0)first[s]=e;else join(first[s],e);
        }
        bool more=true;
        while(more){
            more=false;
            for(int i=0;i<49;i++){
                int j=get(i);
                if(i!=j)more|=join((i%7)*7+i/7,(j%7)*7+j/7);
            }
            int link[49*49];std::fill_n(link,49*49,-1);
            for(int x=0;x<7;x++){
                bool seen[49]={};
                for(int y=0;y<7;y++){
                    int a=get(7*x+y);
                    if(seen[a])return 0;
                    seen[a]=true;
                    for(int z=0;z<7;z++){
                        int key=49*get(a)+get(7*y+z);
                        if(link[key]<0)link[key]=7*x+z;else more|=join(link[key],7*x+z);
                    }
                }
            }
        }
        int count=0;
        for(int i=0;i<49;i++)count+=get(i)==i;
        return count;
    }
};
int main(){
    unsigned char W[36];
    while(std::fread(W,1,36,stdin)==36)std::putchar(Classes().classify(W));
}
