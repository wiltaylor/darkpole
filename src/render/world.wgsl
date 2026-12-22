@group(1) @binding(0) var shadow_map:texture_depth_2d;
@group(1) @binding(1) var shadow_sampler:sampler_comparison;
@group(1) @binding(2) var grit:texture_2d<f32>;
@group(1) @binding(3) var linear_repeat:sampler;

fn grain(uv:vec2f)->vec4f {return textureSampleLevel(grit,linear_repeat,uv,0.);}
fn clouds(uv:vec2f)->f32 {return grain(uv).r;}
fn sky_dir(uv:vec2f)->vec3f {
    return normalize((g.inverse*vec4f(uv*vec2f(2,-2)+vec2f(-1,1),0.4,1.)).xyz);
}
fn winter()->f32 {return g.status.z;}
fn blood()->f32 {
    let delta=g.eye_time.xz-vec2f(0,-1010);
    return (1.-smoothstep(0.,1600.,length(delta)))*(1.-g.status.w);
}
// March, Mere and Spine are continuous climate weights. The dead King's
// domain overrides all three, and the aurora clears after his fall.
fn climate()->vec3f {
    let p=g.eye_time.xz;
    let north=smoothstep(-240.,530.,-p.y);
    let east=smoothstep(-280.,340.,p.x);
    let water=smoothstep(120.,620.,p.x);
    return vec3f(north*east,(1.-north)*water,north*(1.-east))*(1.-blood());
}
fn moon_dir()->vec3f {return normalize(mix(vec3f(0.47,0.456,-0.89),vec3f(0.51,0.296,-0.89),g.status.w));}
fn mist(dir:vec3f)->vec3f {
    let b=blood();
    let az=pow(max(0.,dot(moon_dir(),dir)),4.);
    let biome=climate();
    var col=mix(vec3f(0.107,0.182,0.236),vec3f(0.252,0.089,0.057),biome.x);
    col=mix(col,vec3f(0.072,0.232,0.249),biome.y);
    col=mix(col,vec3f(0.157,0.143,0.257),biome.z);
    col=mix(col,vec3f(0.195,0.066,0.081),b);
    let sunrise=vec3f(0.341,0.394,0.486)+az*vec3f(0.79,0.21,0.047);
    return mix(col*mix(1.,0.86,winter())+az*vec3f(0.118,0.052,0.047),sunrise,g.status.w);
}
fn atmosphere(dir:vec3f)->vec3f {
    let y=dir.y;
    let h=max(0.,y);
    let t=g.eye_time.w;
    let b=blood();
    let biome=climate();
    let horizon=mist(dir);
    let midnight=mix(vec3f(0.004,0.012,0.027),vec3f(0.033,0.005,0.013),b+biome.x*0.78)+vec3f(0.014,0.001,0.021)*biome.z;
    let zenith=mix(midnight,vec3f(0.039,0.146,0.27),g.status.w);
    var color=mix(zenith,horizon,exp(-6.9*h));
    let moon=moon_dir();
    let r=length(dir-moon);
    let radius=0.102+b*0.053-g.status.w*0.048;
    let halo=exp(-3.9*r);
    let crimson=mix(vec3f(1.,0.063,0.021),vec3f(3.2,1.48,0.49),g.status.w);
    color+=crimson*(0.26*halo+0.3*exp(-27.*abs(r-radius)));
    let right=normalize(cross(moon,vec3f(0.,1.,0.)));
    let up=cross(right,moon);
    let moon_uv=vec2f(dot(dir,right),dot(dir,up))/radius;
    let albedo=clouds(moon_uv*0.178)+0.5*clouds(0.43*moon_uv+0.58)+0.13*clouds(2.14*moon_uv);
    let disk=1.-smoothstep(radius-0.001,radius+0.0005,r);
    let crater=clouds(moon_uv*0.375+albedo*0.12);
    let maria=smoothstep(0.54,0.63,crater*0.38+albedo*0.38);
    let rim=smoothstep(0.91,1.,r/radius);
    let regolith=(albedo*1.24+0.56)*(1.-0.49*maria)+rim*1.54;
    color=mix(color,crimson*regolith+vec3f(0.089,0.007,0.004),disk);
    let skyuv=dir.xz/(0.27+h);
    let stars=skyuv*573.;
    let sparkle=hash2(floor(stars));
    let star=1.-smoothstep(0.,0.52,length(fract(stars)-0.5));
    color+=vec3f(0.66,0.83,1.)*star*step(0.996,sparkle)*smoothstep(0.04,0.52,h)*(1.-disk)*(1.-g.status.w);
    // Ribbons follow the magnetic horizon. A second folded band recedes above them.
    let angle=atan2(dir.x,-dir.z);
    let phase=angle*3.+sin(angle*7.-t*0.024)*0.55+t*0.012;
    let flutter=clouds(vec2f(angle*2.41,t*0.008));
    let emerald=mix(vec3f(0.012,0.137,0.108),vec3f(0.009,0.149,0.217),biome.y);
    let ribbons=mix(mix(emerald,vec3f(0.098,0.034,0.18),biome.z),vec3f(0.15,0.029,0.01),biome.x);
    for(var j=0;j<2;j++){
        let band=0.296+0.108*sin(phase)+0.071*cos(phase*2.1)+f32(j)*0.19;
        let v=(y-band)*mix(1.,1.45,f32(j));
        let curtain=exp(-abs(v)*8.8)*smoothstep(-0.032,0.018,v);
        let shafts=clouds(vec2f(angle*1.91+v*0.24+t*0.008,v*0.011))+flutter;
        color+=mix(ribbons,vec3f(0.066,0.011,0.043),clamp(v*4.+b,0.,1.))
                *curtain*shafts*shafts*(1.-disk)*(1.-winter()*0.84)*(1.-g.status.w);
    }
    let uv=dir.xz/(h+0.043)*0.137;
    let cloud1=clouds(uv+vec2f(t*0.0015,0.));
    let cloud2=clouds(uv*1.96+vec2f(t*0.002,-0.13));
    let veil=smoothstep(0.45,0.75,cloud1*0.64+cloud2*0.36+winter()*0.16+biome.x*0.071);
    let cloudlight=horizon*(0.27+exp(-6.2*h)*0.91)+crimson*halo*0.23;
    color=mix(color,cloudlight,veil*0.91);
    color=mix(horizon,color,smoothstep(-0.028,0.138,h));
    return color;
}
@fragment fn fs_sky(s:Screen)->@location(0) vec4f {
    return vec4f(atmosphere(sky_dir(s.uv)),3000.);
}

struct Vert {
    @location(0) p:vec3f, @location(1) n:vec4f, @location(2) color:vec4f,
    @location(3) x:vec4f, @location(4) y:vec4f, @location(5) z:vec4f, @location(6) origin:vec4f,
    @location(7) tint:vec4f,
};
struct Surface {
    @builtin(position) clip:vec4f, @location(0) p:vec3f, @location(1) n:vec3f,
    @location(2) c:vec4f, @location(3) local:vec3f, @location(4) @interpolate(flat) hand:f32,
};
@vertex fn vs_shadow(v:Vert)->@builtin(position) vec4f {
    return g.light*(mat4x4f(v.x,v.y,v.z,v.origin)*vec4f(v.p,1.));
}
@vertex fn vs_main(v:Vert)->Surface {
    var s:Surface;
    let world=mat4x4f(v.x,v.y,v.z,v.origin)*vec4f(v.p,1.);
    s.clip=g.vp*world;
    s.p=world.xyz;
    s.n=normalize(mat3x3f(v.x.xyz,v.y.xyz,v.z.xyz)*v.n.xyz);
    s.c=v.color*abs(v.tint);
    let material=i32(round(v.color.a*255.));
    if v.tint.w<0. {
        if material==16 { s.c=vec4f(v.color.rgb*vec3f(0.71,0.46,0.5),v.color.a); }
        else if material<16 {s.c=vec4f(v.color.rgb*0.88,v.color.a);}
    }else if material==19 {
        // The wardens' seals turn the same sea green as a freed bell.
        s.c=vec4f(0.23,0.83,0.72,v.color.a);
    }
    s.local=v.p;
    s.hand=0.;
    return s;
}
@vertex fn vs_gun(v:Vert)->Surface {
    var s:Surface;
    var clip=g.gun*vec4f(v.p,1.);
    clip.z*=0.045;
    s.clip=clip;
    let rot=mat3x3f(normalize(g.inverse[0].xyz),normalize(g.inverse[1].xyz),-normalize(g.inverse[3].xyz));
    s.p=g.eye_time.xyz+rot*v.p;
    s.n=normalize(rot*v.n.xyz);
    s.c=v.color;
    s.local=v.p;
    s.hand=1.;
    return s;
}
fn pcf(p:vec3f,n:vec3f)->f32 {
    let q=(g.light*vec4f(p+n*0.088,1.)).xyz;
    let uv=q.xy*vec2f(0.5,-0.5)+0.5;
    let edge=max(abs(q.x),abs(q.y));
    if edge>1. {return 1.;}
    var lit=0.;
    for(var j=0;j<4;j++){
        let d=vec2f(f32(j&1),f32(j/2))-0.5;
        lit+=textureSampleCompareLevel(shadow_map,shadow_sampler,uv+d*0.00063,q.z-0.00026);
    }
    return mix(lit*0.25,1.,smoothstep(0.76,1.,edge));
}
fn bricks(uv:vec2f,ratio:f32)->vec2f{
    let iy=floor(uv.y);
    let coord=vec2f(uv.x*ratio+fract(iy*0.5),uv.y);
    let f=fract(coord);
    let gap=min(min(f.x,1.-f.x)/ratio,min(f.y,1.-f.y));
    return vec2f(gap,hash2(floor(coord)));
}
fn snowfield(p:vec3f,n:vec3f,c:vec3f,d:f32)->vec3f{
    let a=clouds(p.xz*0.0095);
    let b=clouds(p.xz*0.137+vec2f(0.142,0.43));
    let fine=grain(p.xz*vec2f(0.28,0.12));
    let wind=clouds(p.xz*vec2f(0.023,0.092));
    let snow=vec3f(0.75,0.823,0.878)*(0.61+0.41*a+0.17*b+0.16*wind);
    let exposed=1.-smoothstep(0.644,0.92,n.y+(a-0.5)*0.54+(c.z-0.5)*0.24);
    var color=mix(snow,vec3f(0.33,0.335,0.365)*(0.64+b),exposed);
    let road=smoothstep(0.21,0.71,c.r+(a-0.5)*0.39+(b-0.5)*0.6);
    let ruts=vec3f(0.361,0.342,0.329)*(0.48+a*0.56+b*0.38);
    let cobble=bricks(p.xz*2.48+0.24*b,0.61);
    let trail=mix(ruts,vec3f(0.6,0.64,0.687),smoothstep(0.49,0.78,wind*0.44+b*0.56));
    let town=1.-smoothstep(34.,48.,length(p.xz-vec2f(0.,2160.)));
    let stone=trail*(0.75+cobble.y*0.36)*(0.56+0.44*smoothstep(0.,0.067,cobble.x));
    color=mix(color,mix(trail,stone,town*(1.-smoothstep(13.,47.,d))),road*0.91);
    let cracks=1.-smoothstep(0.,0.027,abs(0.49-clouds(p.xz*0.048+wind*0.04)));
    color=mix(color,vec3f(0.25,0.46,0.58)*(0.62+b*0.46)+0.16*cracks,c.g);
    let ash=smoothstep(0.,1200.,p.x)*smoothstep(0.,1150.,-p.z);
    let soot=smoothstep(0.23,0.68,a*0.62+b*0.38);
    color=mix(color,color*vec3f(0.57,0.48,0.43),ash*soot);
    return color*(1.+(fine.g-0.5)*0.107*(1.-smoothstep(13.,41.,d)));
}
@fragment fn fs_main(s:Surface)->@location(0) vec4f {
    // Alpha in the HDR target stores linear view depth. Keeping it beside
    // the colour avoids sampling a depth attachment in the film pass.
    let view_depth=0.055/(1.000018-s.clip.z);
    let mat=i32(round(s.c.a*255.));
    let p=s.p;
    let to_eye=g.eye_time.xyz-p;
    let d=max(length(to_eye),0.001);
    let eye=to_eye/d;
    var n=normalize(s.n);
    if dot(n,eye)<-0.12 && mat!=8 {n=-n;}
    let face=abs(n);
    var uv=select(s.local.zy,s.local.xy,face.z>face.x);
    if face.y>0.68 {uv=s.local.xz;}
    let fine=grain(uv*(0.137+s.hand*0.86));
    let macro_grit=clouds(uv*(0.033+s.hand*0.51));
    let detail=1.-smoothstep(12.,62.,d);
    let grime=(fine.g-0.5)*0.17*detail+0.26*(macro_grit-0.5)+0.13*(fine.r-0.5);
    var color=s.c.rgb;
    var reflectance=0.007;
    var smoothness=19.;
    var glow=vec3f(0.);
    if mat==8{
        color=snowfield(p,n,s.c.rgb,d);
        reflectance=0.042+s.c.g*0.37;
        smoothness=49.;
        n=normalize(n+vec3f(fine.g-0.5,0.,fine.b-0.5)*0.069*detail);
    }else if mat>=16{
        glow=color*color*select(select(2.4,4.6,mat==17),8.1,mat==18);
        if mat==16 {glow*=0.79+macro_grit*0.43+0.06*sin(p.x*5.+g.eye_time.w*2.);}
    }else{
        color*=1.+grime;
        if mat==1 || mat==13 {
            let b=bricks(uv*select(2.15,3.76,mat==13)+fine.r*0.046,0.51);
            color*=mix(1.,(0.84+b.y*0.34)*(0.55+0.45*smoothstep(0.,0.059,b.x)),detail);
            color*=0.82+0.39*clouds(uv*0.27);
        }
        if mat==2||mat==9{
            let grain_uv=select(uv,uv.yx,mat==9);
            let fiber=clouds(grain_uv*vec2f(0.08,1.5));
            let seam=abs(fract(grain_uv.y*3.92)-0.49);
            color*=mix(1.,(0.73+fiber*0.54)*(0.64+0.36*smoothstep(0.,0.048,seam)),detail);
        }
        if mat==3||mat==4{
            reflectance=select(0.26,0.53,mat==4);
            smoothness=57.;
            color*=0.8+0.39*fine.r;
            color+=smoothstep(0.79,1.,fine.r)*0.18;
        }
        if mat==5||mat==10{reflectance=select(0.032,0.18,mat==10);}
        if mat==6||mat==12{
            color*=1.+0.064*cos(uv.x*1600.)*cos(uv.y*1320.)*detail;
        }
        if mat==12 {reflectance=0.046;}
        if mat==11 {color*=0.8+0.44*fine.r;}
    }
    let direct=max(dot(n,g.sun.xyz),0.);
    let shadow=pcf(p,n);
    let b=blood();
    let hemi=clamp(n.y*0.47+0.53,0.,1.);
    let biome=climate();
    let azimuth=vec3f(-0.016,0.024,0.018)*biome.y+vec3f(0.019,-0.03,0.014)*biome.z;
    let polar=mix(vec3f(0.115,0.181,0.245),vec3f(0.178,0.139,0.153),biome.x);
    let night=mix(polar+azimuth,vec3f(0.16,0.119,0.168),b)+vec3f(0.19,0.17,0.12)*g.status.w;
    let bounce=mix(vec3f(0.045,0.059,0.079),night,hemi);
    let diffuse=mix(vec3f(0.25,0.374,0.464),vec3f(0.61,0.277,0.166),biome.x);
    let moon=mix(mix(diffuse+azimuth*1.4,vec3f(0.46,0.108,0.12),b),vec3f(1.21,0.79,0.42),g.status.w);
    var light=bounce+moon*direct*shadow*(1.-winter()*0.53);
    let halfway=normalize(g.sun.xyz+eye);
    let fresnel=pow(1.-max(0.,dot(n,eye)),3.);
    var spec=(pow(max(0.,dot(halfway,n)),smoothness)*shadow*moon*1.4+night*hemi*hemi*0.28+fresnel*night)*reflectance;
    if d<75. {
        for(var i=0;i<i32(g.sun.w);i++){
            let lamp=g.lights[i];
            let v=lamp.p.xyz-p;
            let r2=dot(v,v);
            let s2=lamp.p.w*lamp.p.w;
            if r2>=s2 {continue;}
            let direction=v*inverseSqrt(max(0.001,r2));
            let a=1.-r2/s2;
            let atten=lamp.c.xyz*a*a/(1.+0.42*r2);
            light+=atten*max(0.,0.091+dot(n,direction));
            let shine=max(0.,dot(n,normalize(direction+eye)));
            spec+=atten*reflectance*pow(shine,smoothness);
        }
    }
    if s.hand>0. {
        let key=normalize(vec3f(-0.56,0.76,0.26));
        light+=vec3f(0.22,0.265,0.289)+vec3f(0.42,0.34,0.23)*max(0.,dot(n,key));
        spec+=reflectance*fresnel*vec3f(0.26,0.34,0.46);
    }
    var lit=color*color*light+spec+glow;
    // Denser vapour in the valleys, wind-scoured rock above the cloud line.
    let ridge=smoothstep(95.,430.,p.y);
    let fog_rate=(0.00233+0.0057*winter()+biome.y*0.00034)*mix(1.12,0.56,ridge);
    let haze=1.-exp(-pow(max(0.,d-4.)*fog_rate,1.1));
    let cirque=smoothstep(210.,900.,d)*ridge;
    let vapor=mist(-eye)*mix(0.59,1.,smoothstep(20.,490.,d));
    let peaks=lit*0.65+vapor*0.19+vec3f(0.01,0.02,0.03);
    let fogged=mix(mix(lit,peaks,cirque),vapor*(1.-cirque*0.56),haze*(1.-0.31*cirque));
    if d>1770. {
        return vec4f(mix(fogged,atmosphere(-eye),smoothstep(1770.,2500.,d)),view_depth);
    }
    return vec4f(max(fogged,vec3f(0.)),view_depth);
}
struct Sprite {
    @builtin(position) pos:vec4f, @location(0) uv:vec2f,
    @location(1) color:vec4f,@location(2) params:vec2f,
};
@vertex fn vs_particle(@builtin(vertex_index) i:u32,@location(0) p:vec4f,@location(1) color:vec4f,@location(2) params:vec4f)->Sprite {
    let corners=array<vec2f,6>(vec2f(-1,-1),vec2f(1,-1),vec2f(1,1),vec2f(-1,-1),vec2f(1,1),vec2f(-1,1));
    let uv=corners[i];
    let xy=uv*vec2f(p.w,params.x);
    let a=params.z;
    let q=xy.x*vec2f(cos(a),sin(a))+xy.y*vec2f(-sin(a),cos(a));
    let v=p.xyz+normalize(g.inverse[0].xyz)*q.x+normalize(g.inverse[1].xyz)*q.y;
    var out:Sprite;
    out.pos=g.vp*vec4f(v,1.);
    out.uv=uv;
    out.color=vec4f(color.rgb,color.a*exp(-max(0.,out.pos.w)*0.006));
    out.params=params.yw;
    return out;
}
@fragment fn fs_particle(s:Sprite)->@location(0) vec4f {
    let a=s.color.a*pow(max(0.,1.-dot(s.uv,s.uv)),s.params.x);
    return vec4f(s.color.rgb*a,a*(1.-s.params.y));
}
