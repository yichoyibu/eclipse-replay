#include "vendor/stretch/signalsmith-stretch.h"
#include <atomic>
#include <cstdint>
using Stretch=signalsmith::stretch::SignalsmithStretch<float>;
struct Audio { float *planes[8]; uint32_t frames; uint64_t timestamp; };
struct Voice {
 Stretch fx;
 float input[2048],output[2048];
 int last=0;
 Voice(){fx.presetDefault(1,48000);}
};
static std::atomic<int> target{0};
extern "C" void pitch_set(int t){target.store(t);}
static const char* name(void*){return "Eclipse Pitch";}
static void* create(void*,void*){try{return new Voice;}catch(...){return nullptr;}}
static void destroy(void* p){delete static_cast<Voice*>(p);}
static Audio* process(Voice* v,Audio* a){
 int t=target.load();
 if(!a || !a->planes[0] || !t){v->last=0;return a;}
 try{
 if(!v->last)v->fx.reset();
 if(v->last!=t)v->fx.setTransposeSemitones(t*.1f);
 v->last=t;
 auto l=a->planes[0],r=a->planes[1];
 for(unsigned off=0;off<a->frames;){
 unsigned n=std::min(2048u,a->frames-off);
 for(unsigned i=0;i<n;++i)v->input[i]=r?.5f*(l[off+i]+r[off+i]):l[off+i];
 float *in=v->input,*out=v->output;
 v->fx.process(&in,n,&out,n);
 for(unsigned i=0;i<n;++i){l[off+i]=out[i];if(r)r[off+i]=out[i];}
 off+=n;
 }
 }catch(...){v->last=0;return nullptr;}
 return a;
}
// Prefix through filter_audio in libobs 33 obs_source_info.
struct Filter {
 const char* id="eclipse_pitch"; int type=1,flags=2;
 decltype(&name) getname=name; decltype(&create) init=create; decltype(&destroy) freefn=destroy;
 void* unused[12]={};
 decltype(&process) audio=process;
};
extern "C" void pitch_register(void (*reg)(const void*,size_t)){static Filter f;reg(&f,sizeof(f));}
