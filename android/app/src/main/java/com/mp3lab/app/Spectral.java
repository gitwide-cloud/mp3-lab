package com.mp3lab.app;

/** SCNet framing ported from AMP Verse's MIT native worker. Standard radix-2 FFT/OLA. */
final class Spectral {
    static final int FRAMES=485100, FFT=4096, HOP=1024, BINS=2049, TIMES=476, PLANE=BINS*TIMES;
    static final class Input {final float[] values;final double scale;Input(float[] v,double s){values=v;scale=s;}}
    static int reflect(int index,int n){if(n<=1)return 0;int p=2*(n-1),v=((index%p)+p)%p;return v<n?v:p-v;}
    static void fft(double[] re,double[] im,boolean inverse){
        int n=re.length;for(int i=1,j=0;i<n;i++){int bit=n>>1;for(;(j&bit)!=0;bit>>=1)j^=bit;j^=bit;if(i<j){double x=re[i];re[i]=re[j];re[j]=x;x=im[i];im[i]=im[j];im[j]=x;}}
        for(int len=2;len<=n;len<<=1){double angle=(inverse?2:-2)*Math.PI/len,wr=Math.cos(angle),wi=Math.sin(angle);for(int i=0;i<n;i+=len){double r=1,m=0;for(int j=0;j<len/2;j++){int a=i+j,b=a+len/2;double vr=re[b]*r-im[b]*m,vi=re[b]*m+im[b]*r;re[b]=re[a]-vr;im[b]=im[a]-vi;re[a]+=vr;im[a]+=vi;double next=r*wr-m*wi;m=r*wi+m*wr;r=next;}}}
    }
    static Input analyze(float[] audio){
        if(audio.length==0||audio.length%2!=0||audio.length>FRAMES*2)throw new IllegalArgumentException("Invalid stem window");int frames=audio.length/2;double mean=0;for(int i=0;i<frames;i++){if(!Float.isFinite(audio[i*2])||!Float.isFinite(audio[i*2+1]))throw new IllegalArgumentException("Nonfinite audio");mean+=(audio[i*2]+(double)audio[i*2+1])/2;}mean/=frames;
        double variance=0;for(int i=0;i<frames;i++){double d=(audio[i*2]+(double)audio[i*2+1])/2-mean;variance+=d*d;}double scale=Math.sqrt(variance/Math.max(1,frames-1))+1e-8;
        float[] result=new float[4*PLANE];double[] re=new double[FFT],im=new double[FFT];
        for(int ch=0;ch<2;ch++)for(int t=0;t<TIMES;t++){for(int i=0;i<FFT;i++){int at=reflect(t*HOP+i-FFT/2,486400);double value=0;if(at<FRAMES&&(at<frames||frames>FRAMES/2)){int source=at<frames?at:reflect(at,frames);value=(audio[source*2+ch]-mean)/scale;}re[i]=value;im[i]=0;}fft(re,im,false);for(int b=0;b<BINS;b++){result[ch*2*PLANE+b*TIMES+t]=(float)(re[b]/64);result[(ch*2+1)*PLANE+b*TIMES+t]=(float)(im[b]/64);}}
        return new Input(result,scale);
    }
    static float[] synthesize(java.nio.FloatBuffer spec,int source,int frames,double scale){
        if(spec.capacity()!=16*PLANE||frames<1||frames>FRAMES||!Double.isFinite(scale)||scale<=0)throw new IllegalArgumentException("Invalid separated spectrum");
        float[] result=new float[frames*2];int size=(TIMES-1)*HOP+FFT;double[] weight=new double[size];for(int t=0;t<TIMES;t++)for(int i=0;i<FFT;i++)weight[t*HOP+i]++;
        double[] re=new double[FFT],im=new double[FFT],wave=new double[size];
        for(int ch=0;ch<2;ch++){java.util.Arrays.fill(wave,0);for(int t=0;t<TIMES;t++){for(int b=0;b<BINS;b++){double r=spec.get((source*4+ch*2)*PLANE+b*TIMES+t),v=(b==0||b==BINS-1)?0:spec.get((source*4+ch*2+1)*PLANE+b*TIMES+t);if(!Double.isFinite(r)||!Double.isFinite(v))throw new IllegalArgumentException("Invalid model output");re[b]=r;im[b]=v;if(b>0&&b<BINS-1){re[FFT-b]=r;im[FFT-b]=-v;}}fft(re,im,true);for(int i=0;i<FFT;i++)wave[t*HOP+i]+=re[i]/64;}
            for(int f=0;f<frames;f++){int i=f+FFT/2;float value=(float)(wave[i]/weight[i]*scale);if(!Float.isFinite(value))throw new IllegalArgumentException("Invalid separated PCM");result[f*2+ch]=value;}}
        return result;
    }
}
