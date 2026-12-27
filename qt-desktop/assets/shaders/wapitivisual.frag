// SPDX-License-Identifier: AGPL-3.0-only
#version 440
layout(location=0) in vec2 qt_TexCoord0;
layout(location=0) out vec4 fragColor;
layout(std140,binding=0) uniform buf {
    mat4 qt_Matrix;
    float qt_Opacity;
    float motion;
    float low;
    float middle;
    float treble;
    float amplitude;
    float pulse;
    float style;
    vec2 resolution;
} u;
const float PI=3.141592653589793;
vec3 palette(float h){return .55+.45*cos(6.283*(h+vec3(.02,.34,.68)));}
float hash(vec2 q){return fract(sin(dot(q,vec2(127.1,311.7)))*43758.5453);}
float starfield(vec2 p,float t){
    vec2 grid=floor(p*18.),q=fract(p*18.)-.5;
    float h=hash(grid);
    float r=length(q-vec2(hash(grid+3.),hash(grid+7.))*.55+.275);
    return (1.-smoothstep(.005,.075+.03*u.treble,r))*step(.93,h)*(.35+.3*sin(t*.5+h*20.));
}
float glow(float d,float width){return width/(width+max(.0004,d));}
void main(){
    vec2 p=(qt_TexCoord0-.5)*vec2(u.resolution.x/max(u.resolution.y,1.),1.);
    float r=length(p),a=atan(p.y,p.x),t=u.motion,energy=u.amplitude;
    vec3 col=vec3(.012,.018,.045)*exp(-r*r*3.)+starfield(p,t)*vec3(.34,.56,.85);
    if(u.style<.5){
        // Aurora lens: flowing ribbons twisted by bass, harmonics and orbit.
        for(int i=0;i<8;++i){
            float j=float(i),phi=j*.7854+t*.15;
            float angle=a+phi+2.1*r+1.2*sin(r*5.-t*.43);
            float ring=.19+j*.033+(.035+.09*u.low)*sin(angle*3.+t*.8+j*.5);
            float d=abs(r-ring);
            float band=glow(d,.0030+.0035*u.middle)+.14*exp(-d*d*410.);
            float tail=pow(.5+.5*cos(angle*4.+j),2.0);
            col+=palette(.11+j*.095+t*.025+.18*energy)*band*(.40+1.2*tail)*(.65+.50*energy);
            float sparks=pow(.5+.5*cos(angle*13.-t*1.3-j),18.);
            col+=palette(.23+j*.095+t*.025)*sparks*exp(-d*d*5800.)*.42;
        }
        col+=palette(t*.025+.1)*glow(abs(r-.10-.06*u.pulse),.008)*.26;
    } else if(u.style<1.5){
        // Spectral nebula: many elliptical star orbits, luminous dust.
        for(int i=0;i<11;++i){
            float j=float(i),angle=t*.14+j*.5712;
            mat2 rot=mat2(cos(angle),-sin(angle),sin(angle),cos(angle));
            vec2 q=rot*p; q.y*=1.6+.14*sin(j);
            float radius=.12+j*.029+u.low*.07;
            float d=abs(length(q)-radius+.014*sin(atan(q.y,q.x)*4.+t+j));
            float bead=pow(.5+.5*cos(atan(q.y,q.x)*2.-t*.8+j),5.);
            vec3 tint=palette(.55-j*.051+t*.018);
            col+=tint*(glow(d,.0023+.0027*u.treble)+.11*exp(-d*d*550.))*(.40+bead*1.2)*(.8+.32*u.middle);
            float spark=pow(.5+.5*cos(atan(q.y,q.x)*5.-t*.9+j),18.);
            col+=tint*spark*exp(-d*d*6000.)*.7;
        }
        col+=vec3(.48,.14,.72)*exp(-r*r*25.)*(.34+energy*.40);
    } else if(u.style<2.5){
        // Kaleidoscope: twelvefold refracted radial lattice.
        float k=abs(mod(a+t*.12,PI/3.)-PI/6.);
        vec2 q=vec2(cos(k),sin(k))*r;
        float cells=cos((q.x+sin(q.y*9.+t*.62)*.055)*24.+t*.42)
                    *cos((q.y+cos(q.x*8.-t*.5)*.045)*30.);
        float lines=glow(abs(cells),.048+.08*u.middle);
        float caustic=(.5+.5*cos(cells*3.1+r*11.-t*.55));
        float spokes=glow(abs(sin(k*6.)),.035);
        float radial=glow(abs(sin(r*21.-t*.7-u.low*2.)),.036);
        col+=palette(r*.77+t*.033+cells*.13)*(lines*.60+caustic*.065)*(.78+.45*energy);
        col+=palette(.75-r*.35+t*.016)*(spokes*.17+radial*.28);
        col*=.55+.55*exp(-r*.7);
    } else {
        // Harmonic waves: colored filaments crossing a cinematic horizon.
        for(int i=0;i<12;++i){
            float j=float(i),x=p.x;
            float f=sin(x*(6.+j*.55)+t*.71+j*.56)+.42*sin(x*11.-t*.5-j*.37);
            float y=f*(.027+.075*u.low)+(.018*j-.099)*cos(x*2.+t*.19);
            float w=.0027+.003*u.treble;
            float d=abs(p.y-y);
            col+=palette(.47+j*.048+t*.019)*(glow(d,w)+.10*exp(-d*d*650.))*(.66+.55*u.middle);
        }
        float field=exp(-abs(p.y)*14.);
        col+=palette(.61+t*.01)*field*.085;
    }
    float vignette=1.-smoothstep(.28,1.1,r);
    col*=.28+.72*vignette;
    col=pow(vec3(1.)-exp(-col*1.25),vec3(.82)); // bounded, no strobe or white-screen transient
    fragColor=vec4(col,1.)*u.qt_Opacity;
}
