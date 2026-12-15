//! Pure-Rust Liquid Glass engine for NEGATIVE Browser (Windows), powered by
//! the optical model and analytical damped-spring physics of `rust-glass` 0.4.0:
//! - Continuous-curvature superellipse SDF (`sd_squircle`, exponent 2.83)
//! - Dual-ring quarter-circle bevel refraction (`inner` + `outer` + liquid `pinch`)
//! - Far-side chromatic dispersion flip & rim-clarity preservation
//! - Body-colored `dark_edge`, Gaussian specular `rim`, `inner_glow`, and
//!   touch-point radial `press_glow` + caustic tinted drop shadow
//! - Exact closed-form damped harmonic oscillator (`Spring`) for tab-pill
//!   morphing, velocity liquid stretch, press lift, and 0% CPU idle sleep.

#[derive(Clone, Copy, Debug)]
pub struct GlassDefaults {
    pub blur_iterations: u32,
    pub shadow_pad: u32,
    pub refraction: u32,
    pub chroma: u32,
    pub edge_highlight: u32,
    pub specular: u32,
    pub fresnel: u32,
    pub blur_amount: u32,
}

pub const DEFAULTS: GlassDefaults = GlassDefaults {
    blur_iterations: 5,
    shadow_pad: 20,
    refraction: 72,
    chroma: 20,
    edge_highlight: 42,
    specular: 48,
    fresnel: 100,
    blur_amount: 24,
};

pub fn shader_bootstrap() -> String {
    let d = DEFAULTS;
    format!(
        r#"<script>
(()=>{{
/* rust-glass 0.4.0 Optical Shader & Analytical Spring Engine */
const VS_QUAD=`
attribute vec2 a_pos;
varying vec2 v_uv;
void main(){{
 v_uv=a_pos*0.5+0.5;
 gl_Position=vec4(a_pos,0.0,1.0);
}}`;

const FS_BLIT=`
precision mediump float;
uniform sampler2D u_tex;
uniform vec2 u_scale;
uniform vec2 u_offset;
varying vec2 v_uv;
void main(){{
 gl_FragColor=texture2D(u_tex,v_uv*u_scale+u_offset);
}}`;

const FS_BLUR=`
precision mediump float;
uniform sampler2D u_tex;
uniform vec2 u_dir;
varying vec2 v_uv;
void main(){{
 vec4 s=texture2D(u_tex,v_uv)*0.227027;
 s+=texture2D(u_tex,v_uv+u_dir*1.0)*0.194594;
 s+=texture2D(u_tex,v_uv-u_dir*1.0)*0.194594;
 s+=texture2D(u_tex,v_uv+u_dir*2.0)*0.121622;
 s+=texture2D(u_tex,v_uv-u_dir*2.0)*0.121622;
 s+=texture2D(u_tex,v_uv+u_dir*3.0)*0.054054;
 s+=texture2D(u_tex,v_uv-u_dir*3.0)*0.054054;
 s+=texture2D(u_tex,v_uv+u_dir*4.0)*0.016216;
 s+=texture2D(u_tex,v_uv-u_dir*4.0)*0.016216;
 gl_FragColor=s;
}}`;

const VS_GLASS=`
attribute vec2 a_pos;
uniform vec2 u_center;
uniform vec2 u_size;
uniform vec2 u_res;
uniform float u_pad;
varying vec2 v_localPx;
varying vec2 v_px;
void main(){{
 vec2 total=u_size+vec2(u_pad*2.0);
 v_localPx=a_pos*total;
 v_px=u_center+v_localPx;
 vec2 ndc=(v_px/u_res)*2.0-1.0;
 ndc.y=-ndc.y;
 gl_Position=vec4(ndc,0.0,1.0);
}}`;

/* Authentic rust-glass sd_squircle + dual-ring bevel + pinch + caustic shadow + press glow */
const FS_GLASS=`
precision highp float;
uniform sampler2D u_bgTex;
uniform sampler2D u_blurTex;
uniform vec2 u_size;
uniform vec2 u_radius;
uniform float u_power;
uniform vec2 u_res;
uniform float u_dpr;

uniform float u_innerAmt;
uniform float u_innerH;
uniform float u_outerAmt;
uniform float u_outerH;
uniform float u_pinch;
uniform float u_pinchW;
uniform float u_disp;
uniform float u_magnify;
uniform float u_blurMix;
uniform float u_alpha;
uniform float u_sat;
uniform float u_rim;
uniform float u_rimW;
uniform float u_rimBase;
uniform float u_darkEdge;
uniform float u_innerGlow;
uniform float u_innerShadow;
uniform float u_brightness;
uniform float u_isDark;
uniform float u_shadow;
uniform float u_shadowRad;
uniform float u_shadowY;
uniform float u_shadowTint;
uniform vec2 u_glowPos;
uniform float u_glow;
uniform float u_glowRad;
uniform float u_opticalOnly;

varying vec2 v_localPx;
varying vec2 v_px;

/* Signed distance & outward normal of continuous-curvature superellipse (rust-glass common.wgsl) */
vec3 sdSquircle(vec2 p, vec2 half_, vec2 rIn, float n){{
 vec2 r=max(min(rIn,half_),vec2(0.001));
 vec2 s=vec2(p.x>=0.0?1.0:-1.0,p.y>=0.0?1.0:-1.0);
 vec2 q=abs(p)-(half_-r);
 if(q.x>0.0&&q.y>0.0){{
  vec2 u=max(q/r,vec2(1e-4));
  float l=pow(pow(u.x,n)+pow(u.y,n),1.0/n);
  float k=pow(l,1.0-n);
  vec2 g=vec2(pow(u.x,n-1.0),pow(u.y,n-1.0))*k/r;
  float gl=max(length(g),1e-5);
  return vec3((l-1.0)/gl,s*g/gl);
 }}
 vec2 e=q-r;
 if(e.x>e.y)return vec3(e.x,s.x,0.0);
 return vec3(e.y,0.0,s.y);
}}

float edgeAA(float d){{
 return smoothstep(0.75,-0.75,d);
}}

/* Quarter-circle bevel profile: 1 at rim, falling steeply to 0 inside */
float bevel(float t){{
 float u=1.0-clamp(t,0.0,1.0);
 return 1.0-sqrt(max(1.0-u*u,0.0));
}}

float lensShift(float depth, float w){{
 float wide=clamp(1.0+1.4*w,0.45,2.8);
 float d=u_outerAmt*bevel(depth/max(u_outerH,0.5))-u_innerAmt*bevel(depth/max(u_innerH*wide,0.5));
 if(u_pinch>0.0){{
  float h=sin(3.14159265*clamp(depth/max(u_pinchW,1.0),0.0,1.0));
  d+=u_pinch*(1.0+0.28*w)*h*h;
 }}
 return d;
}}

float gauss(float x){{return exp(-x*x);}}
float luma(vec3 c){{return dot(c,vec3(0.299,0.587,0.114));}}
vec3 vibrance(vec3 c,float s){{return max(mix(vec3(luma(c)),c,s),vec3(0.0));}}

vec2 toUV(vec2 px){{
 vec2 q=clamp(px,vec2(1.0),u_res-vec2(1.0));
 return vec2(q.x/u_res.x,1.0-q.y/u_res.y);
}}

vec3 sampleGlassBg(vec2 px,float blurW){{
 vec2 uv=toUV(px);
 vec3 sh=texture2D(u_bgTex,uv).rgb;
 vec3 bl=texture2D(u_blurTex,uv).rgb;
 return mix(sh,bl,clamp(blurW,0.0,1.0));
}}

void main(){{
 vec2 half_=u_size*0.5;
 vec3 f=sdSquircle(v_localPx,half_,u_radius,u_power);
 float d=f.x;
 vec2 n=f.yz;
 float cov=edgeAA(d);
 float fHalf=min(half_.x,half_.y);

 /* Caustic tinted drop shadow under the glass (rust-glass glass.wgsl) */
 vec4 under=vec4(0.0);
 if(cov<1.0&&u_shadow>0.001){{
  float ds=sdSquircle(v_localPx-vec2(0.0,u_shadowY),half_,u_radius,u_power).x;
  float soft=1.0/(1.0+exp(ds/max(u_shadowRad*0.38,0.5)));
  float contact=exp(-max(d,0.0)/max(1.2*u_dpr,0.6))*min(u_darkEdge,0.3)*0.30;
  float sa=clamp(u_shadow*soft+contact,0.0,1.0);
  vec3 srgb=vec3(0.0);
  if(u_shadowTint>0.01&&sa>0.004){{
   vec2 q=v_px-n*(max(d,0.0)+fHalf*0.8);
   vec3 bg=vibrance(texture2D(u_blurTex,toUV(q)).rgb,2.1);
   srgb=min(bg*bg*1.05,vec3(1.0))*u_shadowTint;
  }}
  under=vec4(srgb,sa);
 }}

 if(cov<=0.001){{
  gl_FragColor=under;
  return;
 }}

 float depth=max(-d,0.0);
 vec2 light=normalize(vec2(-0.42,-0.91));
 float facing=dot(n,light);
 float near=max(facing,0.0);
 float far=max(-facing,0.0);

 /* Dispersion flips on the far side where light exits the glass body */
 float even=mix(1.0,-0.55,smoothstep(0.0,0.5,far));
 float disp=u_disp*even;
 vec2 origin=v_px-v_localPx;
 vec2 base=origin+(v_px-origin)/max(u_magnify,0.1);
 float shift=lensShift(depth,0.0);

 /* Rim of real glass stays clearer than its body */
 float rimClear=mix(0.32,1.0,smoothstep(0.0,max(u_innerH,1.0),depth));
 float bMix=u_blurMix*rimClear;

 vec3 c;
 float shiftR=lensShift(depth,disp*0.5)*(1.0+disp);
 float shiftB=lensShift(depth,-disp*0.5)*(1.0-disp);
 c.r=sampleGlassBg(base+n*shiftR,bMix).r;
 c.g=sampleGlassBg(base+n*shift,bMix).g;
 c.b=sampleGlassBg(base+n*shiftB,bMix).b;

 /* Vibrancy & directional body shading */
 c=vibrance(c,u_sat);
 float body=max(min(fHalf*0.95,34.0*u_dpr),1.0);
 float e=1.0-smoothstep(0.0,body,depth);
 c*=1.0-u_innerShadow*e*e*near;
 c=mix(c,vec3(1.0),u_innerGlow*e*e*far);

 /* Body-colored dark refraction line just inside the outline */
 float sd=-d;
 float edgeLine=gauss(max(sd-0.18*u_dpr,0.0)/max(0.45*u_dpr,0.7));
 if(edgeLine>0.01&&u_darkEdge>0.0){{
  vec3 bodyC=vibrance(texture2D(u_blurTex,toUV(origin)).rgb,2.6);
  float k=u_darkEdge*edgeLine*(1.0-0.88*smoothstep(0.1,0.8,far));
  c=mix(c,bodyC*0.48,clamp(k,0.0,0.85));
 }}

 /* Soft curvature turn band */
 float bandW=max(min(u_innerH*0.55,fHalf*0.5),2.0*u_dpr);
 float band=1.0-smoothstep(0.0,bandW,depth);
 vec3 toward=mix(vec3(0.0),vec3(1.0),u_isDark);
 c=mix(c,toward,band*band*mix(0.05,0.02,u_isDark));

 /* Gaussian specular rim + far-side halo */
 float rw=max(u_rimW,0.85);
 float line=gauss((sd-rw*0.55)/(rw*0.68));
 float softRim=exp(-max(sd,0.0)/(rw*3.2));
 float profile=0.56*line+0.44*softRim*(1.0-0.42*u_isDark);
 float halo=exp(-depth/max(2.2*u_dpr,0.8))*min(u_innerGlow*2.4,0.6)*smoothstep(0.0,0.5,far);
 float dir=(1.0-0.85*u_darkEdge)*pow(near,1.6)+pow(far,1.2);
 float key=u_rimBase+(1.0-u_rimBase)*min(dir,1.0);
 vec3 rimRgb=mix(vec3(1.0),min(vibrance(c,1.4)*1.45+vec3(0.15),vec3(1.0)),0.25);
 float rimA=clamp(u_rim*(key*profile+dir*halo),0.0,1.0);
 c=mix(c,rimRgb,rimA);

 c=mix(c,vec3(1.0),u_brightness);

 /* Radial press light spreading from cursor touch point through the body */
 float pressBoost=0.0;
 if(u_glow>0.002){{
  vec2 gq=(v_localPx-u_glowPos)/max(u_glowRad,1.0);
  float gw=u_glow*exp(-dot(gq,gq)*1.55);
  pressBoost=clamp(gw*0.38+gw*profile*0.65,0.0,0.9);
  c=mix(c,vec3(1.0),pressBoost);
 }}

 if(u_opticalOnly>0.5){{
  float optical=clamp(rimA*1.08+pressBoost+u_innerGlow*e*far*0.85+band*0.18+abs(shift)*0.008,0.0,0.94);
  float a=cov*clamp(max(u_alpha,optical),0.0,0.96);
  gl_FragColor=vec4(clamp(c,vec3(0.0),vec3(1.0)),a);
 }}else{{
  float a=cov*u_alpha;
  gl_FragColor=vec4(clamp(c,vec3(0.0),vec3(1.0)),a);
 }}
}}`;

const BLUR_ITERATIONS={blur_iter};
const SHADOW_PAD={shadow_pad};

/* Exact analytical damped harmonic oscillator from rust-glass/src/animation.rs */
class Spring{{
 constructor(v=0){{this.value=v;this.velocity=0;this.started=false;}}
 set(v){{this.value=v;this.velocity=0;this.started=true;}}
 step(target,response,damping,dt,precision=0.002){{
  if(!this.started){{this.set(target);return false;}}
  const w=(Math.PI*2)/Math.max(response,0.02);
  const z=Math.max(0.05,Math.min(1.0,damping));
  const x0=this.value-target,v0=this.velocity;
  let x,v,reach;
  if(z>0.999){{
   const c=v0+w*x0,e=Math.exp(-w*dt);
   x=(x0+c*dt)*e;v=(v0-w*c*dt)*e;
   reach=Math.abs(x)+Math.abs(v+w*x)/(Math.E*w);
  }}else{{
   const wd=w*Math.sqrt(1-z*z),e=Math.exp(-z*w*dt);
   const s=Math.sin(wd*dt),c=Math.cos(wd*dt);
   const b=(v0+z*w*x0)/wd;
   x=e*(x0*c+b*s);v=e*(v0*c-(z*w*b+wd*x0)*s);
   reach=Math.hypot(x,(v+z*w*x)/wd);
  }}
  this.value=target+x;this.velocity=v;
  if(reach<precision){{this.value=target;this.velocity=0;return false;}}
  return true;
 }}
}}

/* rust-glass Corner::Radius continuous superellipse resolver */
function resolveCorner(w,h,r,capsule){{
 const halfMin=Math.min(w,h)*0.5;
 if(capsule){{
  const rx=Math.min(w*0.5,halfMin*1.16),ry=Math.min(h*0.5,halfMin*1.16);
  const ratio=Math.max(w,h)/Math.max(Math.min(w,h),0.1);
  const k=Math.max(0,Math.min(1,(ratio-1)/0.3));
  return {{rx:halfMin+(rx-halfMin)*k,ry:halfMin+(ry-halfMin)*k,power:2.0+0.18*k}};
 }}
 const want=r*1.35;
 const room=Math.max(0,halfMin-r)/Math.max(want-r,0.01);
 const k=Math.max(0,Math.min(1,room));
 const rad=Math.max(0.5,Math.min(r,halfMin)+(want-Math.min(r,halfMin))*k);
 return {{rx:rad,ry:rad,power:2.0+0.83*k}};
}}

/* Official rust-glass Material presets */
const PRESETS={{
 regular:{{refract:17,depth:13,outer:3.0,outerD:4.0,pinch:0.0,pinchW:20,disp:0.14,blur:0.35,mag:1.0,sat:1.38,rim:0.78,rimW:0.9,rimBase:0.34,darkEdge:0.22,glow:0.18,shade:0.06,shadow:0.18,shadowR:15,shadowY:5,shadowT:0.38}},
 clear:  {{refract:24,depth:18,outer:4.0,outerD:4.0,pinch:0.0,pinchW:20,disp:0.24,blur:0.08,mag:1.02,sat:1.25,rim:0.90,rimW:0.85,rimBase:0.28,darkEdge:0.32,glow:0.15,shade:0.07,shadow:0.16,shadowR:14,shadowY:5,shadowT:0.55}},
 thick:  {{refract:32,depth:24,outer:4.0,outerD:5.0,pinch:0.0,pinchW:22,disp:0.12,blur:0.78,mag:1.0,sat:1.52,rim:0.72,rimW:1.05,rimBase:0.38,darkEdge:0.18,glow:0.14,shade:0.05,shadow:0.26,shadowR:24,shadowY:9,shadowT:0.32}},
 lens:   {{refract:24,depth:11,outer:5.5,outerD:2.0,pinch:5.5,pinchW:24,disp:0.32,blur:0.02,mag:1.08,sat:1.14,rim:0.98,rimW:0.8,rimBase:0.14,darkEdge:0.72,glow:0.22,shade:0.09,shadow:0.20,shadowR:11,shadowY:5,shadowT:0.88}}
}};

function compileShader(gl,type,src){{
 const s=gl.createShader(type);gl.shaderSource(s,src);gl.compileShader(s);
 if(!gl.getShaderParameter(s,gl.COMPILE_STATUS)){{gl.deleteShader(s);return null;}}
 return s;
}}
function linkProgram(gl,vs,fs){{
 const v=compileShader(gl,gl.VERTEX_SHADER,vs),f=compileShader(gl,gl.FRAGMENT_SHADER,fs);
 if(!v||!f)return null;
 const p=gl.createProgram();gl.attachShader(p,v);gl.attachShader(p,f);gl.linkProgram(p);
 gl.deleteShader(v);gl.deleteShader(f);
 if(!gl.getProgramParameter(p,gl.LINK_STATUS)){{gl.deleteProgram(p);return null;}}
 return p;
}}
function makeFBO(gl,w,h){{
 const tex=gl.createTexture();gl.bindTexture(gl.TEXTURE_2D,tex);
 gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA,w,h,0,gl.RGBA,gl.UNSIGNED_BYTE,null);
 gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.LINEAR);
 gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MAG_FILTER,gl.LINEAR);
 gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_WRAP_S,gl.CLAMP_TO_EDGE);
 gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_WRAP_T,gl.CLAMP_TO_EDGE);
 const fbo=gl.createFramebuffer();gl.bindFramebuffer(gl.FRAMEBUFFER,fbo);
 gl.framebufferTexture2D(gl.FRAMEBUFFER,gl.COLOR_ATTACHMENT0,gl.TEXTURE_2D,tex,0);
 gl.bindFramebuffer(gl.FRAMEBUFFER,null);
 return {{fbo,tex,w,h}};
}}
function freeFBO(gl,o){{if(!o)return;gl.deleteFramebuffer(o.fbo);gl.deleteTexture(o.tex);}}

class RustGlassPipeline{{
 constructor(canvas){{
  this.canvas=canvas;
  this.gl=canvas.getContext('webgl',{{alpha:true,premultipliedAlpha:false,antialias:false,preserveDrawingBuffer:false}});
  if(!this.gl)return;
  const gl=this.gl;
  this.blitP=linkProgram(gl,VS_QUAD,FS_BLIT);
  this.blurP=linkProgram(gl,VS_QUAD,FS_BLUR);
  this.glassP=linkProgram(gl,VS_GLASS,FS_GLASS);
  if(!this.blitP||!this.blurP||!this.glassP){{this.gl=null;return}}
  this.blitU=this._uloc(this.blitP,['u_tex','u_scale','u_offset']);
  this.blurU=this._uloc(this.blurP,['u_tex','u_dir']);
  this.glassU=this._uloc(this.glassP,[
   'u_bgTex','u_blurTex','u_center','u_size','u_radius','u_power','u_res','u_pad','u_dpr',
   'u_innerAmt','u_innerH','u_outerAmt','u_outerH','u_pinch','u_pinchW','u_disp','u_magnify',
   'u_blurMix','u_alpha','u_sat','u_rim','u_rimW','u_rimBase','u_darkEdge',
   'u_innerGlow','u_innerShadow','u_brightness','u_isDark','u_shadow','u_shadowRad',
   'u_shadowY','u_shadowTint','u_glowPos','u_glow','u_glowRad','u_opticalOnly'
  ]);
  this.quadBuf=gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER,this.quadBuf);
  gl.bufferData(gl.ARRAY_BUFFER,new Float32Array([-1,-1,1,-1,-1,1,1,1]),gl.STATIC_DRAW);
  this.panelBuf=gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER,this.panelBuf);
  gl.bufferData(gl.ARRAY_BUFFER,new Float32Array([-.5,-.5,.5,-.5,-.5,.5,.5,.5]),gl.STATIC_DRAW);
  this.bgTex=null;this.fboBg=null;this.fboBlurA=null;this.fboBlurB=null;this.w=0;this.h=0;
 }}
 _uloc(p,names){{const m={{}};for(const n of names)m[n]=this.gl.getUniformLocation(p,n);return m;}}
 _drawQuad(p,buf){{
  const gl=this.gl,loc=gl.getAttribLocation(p,'a_pos');
  gl.bindBuffer(gl.ARRAY_BUFFER,buf);gl.enableVertexAttribArray(loc);
  gl.vertexAttribPointer(loc,2,gl.FLOAT,false,0,0);gl.drawArrays(gl.TRIANGLE_STRIP,0,4);
 }}
 ensureSize(w,h){{
  if(!this.gl||w<=0||h<=0)return false;
  if(this.w===w&&this.h===h&&this.fboBg)return true;
  const gl=this.gl;this.w=w;this.h=h;this.canvas.width=w;this.canvas.height=h;
  freeFBO(gl,this.fboBg);freeFBO(gl,this.fboBlurA);freeFBO(gl,this.fboBlurB);
  const bw=Math.max(1,Math.round(w*0.5)),bh=Math.max(1,Math.round(h*0.5));
  this.fboBg=makeFBO(gl,w,h);this.fboBlurA=makeFBO(gl,bw,bh);this.fboBlurB=makeFBO(gl,bw,bh);
  return true;
 }}
 uploadBackdrop(srcCanvas,blurAmount){{
  if(!this.gl||!this.fboBg)return;
  const gl=this.gl;
  if(!this.bgTex)this.bgTex=gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D,this.bgTex);
  gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL,1);
  gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA,gl.RGBA,gl.UNSIGNED_BYTE,srcCanvas);
  gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.LINEAR);
  gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MAG_FILTER,gl.LINEAR);
  gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_WRAP_S,gl.CLAMP_TO_EDGE);
  gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_WRAP_T,gl.CLAMP_TO_EDGE);
  gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL,0);

  gl.bindFramebuffer(gl.FRAMEBUFFER,this.fboBg.fbo);gl.viewport(0,0,this.w,this.h);
  gl.useProgram(this.blitP);gl.activeTexture(gl.TEXTURE0);gl.bindTexture(gl.TEXTURE_2D,this.bgTex);
  gl.uniform1i(this.blitU.u_tex,0);gl.uniform2f(this.blitU.u_scale,1,1);gl.uniform2f(this.blitU.u_offset,0,0);
  this._drawQuad(this.blitP,this.quadBuf);

  const bw=this.fboBlurA.w,bh=this.fboBlurA.h;
  gl.bindFramebuffer(gl.FRAMEBUFFER,this.fboBlurA.fbo);gl.viewport(0,0,bw,bh);
  gl.bindTexture(gl.TEXTURE_2D,this.fboBg.tex);this._drawQuad(this.blitP,this.quadBuf);

  if(blurAmount>0.005){{
   const spread=0.6+blurAmount*2.4;gl.useProgram(this.blurP);gl.uniform1i(this.blurU.u_tex,0);
   for(let i=0;i<BLUR_ITERATIONS;i++){{
    gl.bindFramebuffer(gl.FRAMEBUFFER,this.fboBlurB.fbo);gl.viewport(0,0,bw,bh);
    gl.bindTexture(gl.TEXTURE_2D,this.fboBlurA.tex);gl.uniform2f(this.blurU.u_dir,spread/bw,0);
    this._drawQuad(this.blurP,this.quadBuf);
    gl.bindFramebuffer(gl.FRAMEBUFFER,this.fboBlurA.fbo);
    gl.bindTexture(gl.TEXTURE_2D,this.fboBlurB.tex);gl.uniform2f(this.blurU.u_dir,0,spread/bh);
    this._drawQuad(this.blurP,this.quadBuf);
   }}
  }}
  gl.bindFramebuffer(gl.FRAMEBUFFER,null);
 }}
 clear(){{
  if(!this.gl)return;const gl=this.gl;
  gl.bindFramebuffer(gl.FRAMEBUFFER,null);gl.viewport(0,0,this.w,this.h);
  gl.clearColor(0,0,0,0);gl.clear(gl.COLOR_BUFFER_BIT);
 }}
 drawGlass(cx,cy,pw,ph,dpr,o){{
  if(!this.gl||!this.fboBg)return;const gl=this.gl,u=this.glassU;
  gl.enable(gl.BLEND);gl.blendFunc(gl.SRC_ALPHA,gl.ONE_MINUS_SRC_ALPHA);
  gl.useProgram(this.glassP);
  gl.activeTexture(gl.TEXTURE0);gl.bindTexture(gl.TEXTURE_2D,this.fboBg.tex);gl.uniform1i(u.u_bgTex,0);
  gl.activeTexture(gl.TEXTURE1);gl.bindTexture(gl.TEXTURE_2D,this.fboBlurA.tex);gl.uniform1i(u.u_blurTex,1);
  gl.bindFramebuffer(gl.FRAMEBUFFER,null);gl.viewport(0,0,this.w,this.h);
  gl.uniform2f(u.u_res,this.w,this.h);
  gl.uniform1f(u.u_dpr,dpr);
  gl.uniform2f(u.u_center,cx*dpr,cy*dpr);
  gl.uniform2f(u.u_size,pw*dpr,ph*dpr);
  gl.uniform2f(u.u_radius,o.rx*dpr,o.ry*dpr);
  gl.uniform1f(u.u_power,o.power);
  gl.uniform1f(u.u_pad,SHADOW_PAD*dpr);
  gl.uniform1f(u.u_innerAmt,o.innerAmt*dpr);
  gl.uniform1f(u.u_innerH,o.innerH*dpr);
  gl.uniform1f(u.u_outerAmt,o.outerAmt*dpr);
  gl.uniform1f(u.u_outerH,o.outerH*dpr);
  gl.uniform1f(u.u_pinch,o.pinch*dpr);
  gl.uniform1f(u.u_pinchW,o.pinchW*dpr);
  gl.uniform1f(u.u_disp,o.disp);
  gl.uniform1f(u.u_magnify,o.magnify);
  gl.uniform1f(u.u_blurMix,o.blurMix);
  gl.uniform1f(u.u_alpha,o.alpha);
  gl.uniform1f(u.u_sat,o.sat);
  gl.uniform1f(u.u_rim,o.rim);
  gl.uniform1f(u.u_rimW,o.rimW*dpr);
  gl.uniform1f(u.u_rimBase,o.rimBase);
  gl.uniform1f(u.u_darkEdge,o.darkEdge);
  gl.uniform1f(u.u_innerGlow,o.innerGlow);
  gl.uniform1f(u.u_innerShadow,o.innerShadow);
  gl.uniform1f(u.u_brightness,o.brightness);
  gl.uniform1f(u.u_isDark,o.isDark?1:0);
  gl.uniform1f(u.u_shadow,o.shadow);
  gl.uniform1f(u.u_shadowRad,o.shadowRad*dpr);
  gl.uniform1f(u.u_shadowY,o.shadowY*dpr);
  gl.uniform1f(u.u_shadowTint,o.shadowTint);
  gl.uniform2f(u.u_glowPos,(o.glowX||0)*dpr,(o.glowY||0)*dpr);
  gl.uniform1f(u.u_glow,o.glow||0);
  gl.uniform1f(u.u_glowRad,(o.glowRad||40)*dpr);
  gl.uniform1f(u.u_opticalOnly,o.opticalOnly?1:0);
  this._drawQuad(this.glassP,this.panelBuf);
  gl.disable(gl.BLEND);
 }}
}}

const stageCanvas=document.createElement('canvas');
stageCanvas.id='lg-webgl-stage';
stageCanvas.setAttribute('aria-hidden','true');
document.body.prepend(stageCanvas);

const bgCanvas=document.createElement('canvas');
const bgCtx=bgCanvas.getContext('2d');
const pipeline=new RustGlassPipeline(stageCanvas);

let active=false,dirtyBackdrop=true,rafId=0,lastFrameTs=0,lastCfg=null,lastIsLight=false,hoverEl=null,pressEl=null;
let pressLocalX=0,pressLocalY=0;
const pressGlowSpring=new Spring(0);
const tabSpringX=new Spring(0),tabSpringW=new Spring(0);

function readCssColor(prop,fallback){{
 const v=getComputedStyle(document.body).getPropertyValue(prop).trim()||getComputedStyle(document.documentElement).getPropertyValue(prop).trim();
 return v||fallback;
}}

function paintAmbientBackdrop(w,h){{
 bgCanvas.width=w;bgCanvas.height=h;
 const accent=readCssColor('--accent','#ff6073');
 const canvasCol=readCssColor('--canvas',lastIsLight?'#f2f5fb':'#10121a');
 const surfaceCol=readCssColor('--surface',lastIsLight?'#ffffff':'#1d202c');
 bgCtx.clearRect(0,0,w,h);
 const gBase=bgCtx.createLinearGradient(0,0,w,h);
 if(lastIsLight){{gBase.addColorStop(0,'#f8faff');gBase.addColorStop(0.5,canvasCol);gBase.addColorStop(1,'#e5ecf7');}}
 else{{gBase.addColorStop(0,'#0c0e16');gBase.addColorStop(0.5,canvasCol);gBase.addColorStop(1,'#151927');}}
 bgCtx.fillStyle=gBase;bgCtx.fillRect(0,0,w,h);
 const ribbons=[
  [w*0.18,h*0.14,Math.max(w,h)*0.44,accent,lastIsLight?0.30:0.34],
  [w*0.82,h*0.20,Math.max(w,h)*0.40,lastIsLight?'#60a5fa':'#4f46e5',0.26],
  [w*0.50,h*0.80,Math.max(w,h)*0.46,accent,0.22],
  [w*0.15,h*0.74,Math.max(w,h)*0.32,surfaceCol,0.36]
 ];
 for(const [x,y,r,col,alpha] of ribbons){{
  bgCtx.save();bgCtx.globalAlpha=alpha;
  const rg=bgCtx.createRadialGradient(x,y,0,x,y,r);rg.addColorStop(0,col);rg.addColorStop(1,'transparent');
  bgCtx.fillStyle=rg;bgCtx.fillRect(0,0,w,h);bgCtx.restore();
 }}
 bgCtx.save();bgCtx.globalAlpha=lastIsLight?0.20:0.11;
 bgCtx.strokeStyle=lastIsLight?'#ffffff':'#dbeafe';bgCtx.lineWidth=Math.max(2,w*0.0035);
 for(let i=-2;i<7;i++){{bgCtx.beginPath();bgCtx.moveTo(i*w*0.21,0);bgCtx.lineTo(i*w*0.21+h*0.42,h);bgCtx.stroke();}}
 bgCtx.restore();
}}

function getParams(cfg){{
 const c=cfg||{{}};
 const num=(v,d,lo,hi)=>{{const n=Number(v);return Number.isFinite(n)?Math.max(lo,Math.min(hi,n)):d}};
 const presetKey=PRESETS[c.glassPreset]?c.glassPreset:(Number(c.glassBevel)===1?'lens':'regular');
 const pr=PRESETS[presetKey];
 const refrScale=num(c.glassRefraction,{refraction},0,150)/72;
 const chromaScale=num(c.glassChroma,{chroma},0,100)/20;
 const edgeScale=num(c.glassEdge,{edge},0,100)/42;
 const specScale=num(c.glassSpecular,{specular},0,100)/48;
 const fresScale=num(c.glassFresnel,{fresnel},0,150)/100;
 const blurVal=num(c.glassBlur,{blur},0,100)/100;
 return {{
  pr,
  presetKey,
  innerAmt:pr.refract*refrScale,
  innerH:pr.depth,
  outerAmt:pr.outer*refrScale,
  outerH:pr.outerD,
  pinch:pr.pinch*refrScale,
  pinchW:pr.pinchW,
  disp:pr.disp*chromaScale,
  magnify:pr.mag,
  blurAmount:blurVal,
  blurMix:Math.min(1,pr.blur*0.5+blurVal*0.75),
  rim:Math.min(1.25,pr.rim*specScale),
  rimW:pr.rimW,
  rimBase:pr.rimBase,
  darkEdge:pr.darkEdge*edgeScale,
  innerGlow:pr.glow*fresScale,
  innerShadow:pr.shade,
  sat:pr.sat,
  shadow:pr.shadow,
  shadowR:pr.shadowR,
  shadowY:pr.shadowY,
  shadowT:pr.shadowT,
  alpha:Math.max(0.08,Math.min(0.70,(num(c.glassOpacity,12,0,75)+8)/100)),
  radius:num(c.glassRadius,14,0,24)
 }};
}}

function collectTargets(){{
 const list=[],centerOpen=document.body.classList.contains('center-open');
 const selectors=centerOpen
  ?['.tab.active','nav form.addr','#ramButton','#rail button.on']
  :['.tab.active','nav form.addr','#ramButton','.hero .search','.links button','.toolshelf button','#stats div'];
 for(const sel of selectors){{
  document.querySelectorAll(sel).forEach(el=>{{
   if(!el||el.hidden||el.closest('[hidden]'))return;
   const r=el.getBoundingClientRect();
   if(r.width<16||r.height<16||r.bottom<0||r.top>window.innerHeight||r.right<0||r.left>window.innerWidth)return;
   const cs=getComputedStyle(el);
   if(cs.visibility==='hidden'||cs.display==='none'||parseFloat(cs.opacity)<0.05)return;
   const br=parseFloat(cs.borderTopLeftRadius)||14;
   list.push({{el,r,br,isActiveTab:el.classList.contains('tab')&&el.classList.contains('active'),capsule:br>=Math.min(r.width,r.height)*0.46}});
  }});
 }}
 return list;
}}

function renderStage(now){{
 rafId=0;
 if(!active||!pipeline.gl)return;
 const dt=lastFrameTs?Math.min(0.05,Math.max(0.004,(now-lastFrameTs)/1000)):1/60;
 lastFrameTs=now;

 const dpr=Math.min(window.devicePixelRatio||1,2);
 const cw=Math.max(1,Math.round(window.innerWidth*dpr)),ch=Math.max(1,Math.round(window.innerHeight*dpr));
 const p=getParams(lastCfg);
 if(pipeline.w!==cw||pipeline.h!==ch){{pipeline.ensureSize(cw,ch);dirtyBackdrop=true;}}
 if(dirtyBackdrop){{paintAmbientBackdrop(cw,ch);pipeline.uploadBackdrop(bgCanvas,p.blurAmount);dirtyBackdrop=false;}}
 pipeline.clear();

 let keepAnimating=pressGlowSpring.step(pressEl?1.0:0.0,0.34,0.66,dt,0.004);
 const targets=collectTargets();

 for(const t of targets){{
  let cx=t.r.left+t.r.width*0.5,cy=t.r.top+t.r.height*0.5,pw=t.r.width,ph=t.r.height;
  if(t.isActiveTab){{
   const mx=tabSpringX.step(cx,0.34,0.82,dt,0.08);
   const mw=tabSpringW.step(pw,0.34,0.82,dt,0.08);
   if(mx||mw)keepAnimating=true;
   cx=tabSpringX.value;
   /* Liquid velocity stretch along motion axis (rust-glass liquidity) */
   const stretch=Math.min(14,Math.abs(tabSpringX.velocity)*0.012);
   pw=tabSpringW.value+stretch;
   ph=Math.max(18,ph-stretch*0.18);
  }}
  const hovered=hoverEl&&t.el===hoverEl;
  const isPressedTarget=pressEl&&t.el===pressEl;
  const glowVal=(isPressedTarget||pressGlowSpring.value>0.01&&hoverEl===t.el)?pressGlowSpring.value:0;
  if(isPressedTarget){{pw*=1.018;ph*=0.975;}}
  const cr=resolveCorner(pw,ph,t.br,t.capsule);
  pipeline.drawGlass(cx,cy,pw,ph,dpr,{{
   rx:cr.rx,ry:cr.ry,power:cr.power,
   innerAmt:p.innerAmt*(isPressedTarget?0.82:1.0),
   innerH:Math.min(p.innerH,Math.min(pw,ph)*0.45),
   outerAmt:p.outerAmt,outerH:p.outerH,
   pinch:t.isActiveTab?Math.max(p.pinch,2.8):p.pinch,
   pinchW:p.pinchW,
   disp:p.disp*(t.isActiveTab?1.25:1.0),
   magnify:t.isActiveTab?1.03:p.magnify,
   blurMix:p.blurMix,
   alpha:p.alpha,
   sat:p.sat,
   rim:p.rim*(hovered?1.22:1.0),
   rimW:p.rimW,
   rimBase:p.rimBase,
   darkEdge:p.darkEdge,
   innerGlow:p.innerGlow*(hovered?1.2:1.0),
   innerShadow:p.innerShadow,
   brightness:hovered?0.05:0.0,
   isDark:!lastIsLight,
   shadow:lastIsLight?p.shadow*0.65:p.shadow,
   shadowRad:p.shadowR,
   shadowY:isPressedTarget?p.shadowY*0.5:p.shadowY,
   shadowTint:p.shadowT,
   glowX:pressLocalX,
   glowY:pressLocalY,
   glow:glowVal,
   glowRad:Math.max(pw,ph)*0.65,
   opticalOnly:true
  }});
 }}

 if(keepAnimating)rafId=requestAnimationFrame(renderStage);
 else lastFrameTs=0;
}}

function scheduleRender(backdropDirty=false){{
 if(backdropDirty)dirtyBackdrop=true;
 if(!active||rafId)return;
 rafId=requestAnimationFrame(renderStage);
}}

let resizeTimer=0;
window.addEventListener('resize',()=>{{clearTimeout(resizeTimer);resizeTimer=setTimeout(()=>scheduleRender(true),85);}},{{passive:true}});
document.addEventListener('scroll',()=>scheduleRender(false),{{passive:true,capture:true}});
document.addEventListener('pointermove',e=>{{
 if(!active)return;
 const t=e.target&&e.target.closest?e.target.closest('.tab.active,nav form.addr,#ramButton,.hero .search,.links button,.toolshelf button,#rail button.on'):null;
 if(t){{const r=t.getBoundingClientRect();pressLocalX=e.clientX-(r.left+r.width*0.5);pressLocalY=e.clientY-(r.top+r.height*0.5);}}
 if(t!==hoverEl){{hoverEl=t;scheduleRender(false);}}
}},{{passive:true}});
document.addEventListener('pointerdown',e=>{{
 if(!active)return;
 const t=e.target&&e.target.closest?e.target.closest('.tab.active,nav form.addr,#ramButton,.hero .search,.links button,.toolshelf button,#rail button.on'):null;
 if(t){{
  const r=t.getBoundingClientRect();
  pressLocalX=e.clientX-(r.left+r.width*0.5);
  pressLocalY=e.clientY-(r.top+r.height*0.5);
  hoverEl=t;pressEl=t;scheduleRender(false);
 }}
}},{{passive:true}});
document.addEventListener('pointerup',()=>{{if(pressEl){{pressEl=null;scheduleRender(false);}}}},{{passive:true}});

const mo=new MutationObserver(()=>scheduleRender(false));
mo.observe(document.body,{{attributes:true,attributeFilter:['class','data-style','data-theme'],subtree:false}});
const mainEl=document.querySelector('main');
if(mainEl)mo.observe(mainEl,{{attributes:true,attributeFilter:['hidden'],subtree:false}});
const tabsEl=document.querySelector('#tabs');
if(tabsEl)mo.observe(tabsEl,{{attributes:true,attributeFilter:['class'],childList:true,subtree:false}});

/* ── Interactive Settings Material Lab (rust-glass Showcase Lab) ── */
let previewState=null;
function paintLabScene(ctx,w,h,accent,isLight){{
 const g=ctx.createLinearGradient(0,0,w,h);
 if(isLight){{g.addColorStop(0,'#e0f2fe');g.addColorStop(0.5,'#fce7f3');g.addColorStop(1,'#ede9fe');}}
 else{{g.addColorStop(0,'#090d1a');g.addColorStop(0.5,'#17143a');g.addColorStop(1,'#0b1324');}}
 ctx.fillStyle=g;ctx.fillRect(0,0,w,h);

 /* Vivid diagonal color ribbons like rust-glass preview/lab-clear.jpg */
 const cols=[accent,'#38bdf8','#a855f7','#34d399','#fb923c'];
 for(let i=0;i<cols.length;i++){{
  ctx.save();
  ctx.translate(w*(0.15+i*0.18),h*0.5);
  ctx.rotate(-0.48);
  const rg=ctx.createLinearGradient(0,-h,0,h);
  rg.addColorStop(0,'transparent');rg.addColorStop(0.5,cols[i]);rg.addColorStop(1,'transparent');
  ctx.globalAlpha=isLight?0.55:0.62;
  ctx.fillStyle=rg;
  ctx.fillRect(-w*0.055,-h,w*0.11,h*2);
  ctx.restore();
 }}
 ctx.save();
 ctx.strokeStyle=isLight?'rgba(15,23,42,0.10)':'rgba(255,255,255,0.10)';ctx.lineWidth=1;
 const step=Math.max(18,Math.round(h*0.14));
 for(let x=step;x<w;x+=step){{ctx.beginPath();ctx.moveTo(x,0);ctx.lineTo(x,h);ctx.stroke()}}
 for(let y=step;y<h;y+=step){{ctx.beginPath();ctx.moveTo(0,y);ctx.lineTo(w,y);ctx.stroke()}}
 ctx.fillStyle=isLight?'rgba(15,23,42,0.88)':'rgba(255,255,255,0.95)';
 ctx.font=`800 ${{Math.round(h*0.25)}}px "Segoe UI Variable","Segoe UI",sans-serif`;
 ctx.textAlign='center';ctx.textBaseline='middle';ctx.fillText('NEGATIVE',w*0.5,h*0.43);
 ctx.fillStyle=isLight?'rgba(15,23,42,0.60)':'rgba(226,232,240,0.75)';
 ctx.font=`500 ${{Math.round(h*0.10)}}px "Segoe UI Variable","Segoe UI",sans-serif`;
 ctx.fillText('rust-glass Material Lab · Merceği sürükleyin',w*0.5,h*0.73);
 ctx.restore();
}}

function renderPreview(now){{
 if(!previewState||!previewState.pipe.gl)return;
 if(!document.body.contains(previewState.box)){{previewState=null;return}}
 const st=previewState;
 st.raf=0;
 const rect=st.box.getBoundingClientRect();
 if(rect.width<20||rect.height<20)return;
 const ts=now||performance.now();
 const dt=st.lastTs?Math.min(0.05,Math.max(0.004,(ts-st.lastTs)/1000)):1/60;
 st.lastTs=ts;
 const dpr=Math.min(window.devicePixelRatio||1,2),cw=Math.round(rect.width*dpr),ch=Math.round(rect.height*dpr);
 const p=getParams(lastCfg),accent=readCssColor('--accent','#ff6073');
 if(st.pipe.w!==cw||st.pipe.h!==ch){{
  st.pipe.ensureSize(cw,ch);st.bgCanvas.width=cw;st.bgCanvas.height=ch;
  st.sceneCanvas.width=cw;st.sceneCanvas.height=ch;st.sceneDirty=true;
 }}
 if(st.sceneDirty||st.lastBlur!==p.blurAmount||st.lastAccent!==accent||st.lastLight!==lastIsLight){{
  paintLabScene(st.bgCtx,cw,ch,accent,lastIsLight);
  st.sceneCtx.clearRect(0,0,cw,ch);st.sceneCtx.drawImage(st.bgCanvas,0,0);
  st.pipe.uploadBackdrop(st.bgCanvas,p.blurAmount);
  st.sceneDirty=false;st.lastBlur=p.blurAmount;st.lastAccent=accent;st.lastLight=lastIsLight;
 }}
 const tx=Math.max(88,Math.min(rect.width-88,st.tx*rect.width));
 const ty=Math.max(46,Math.min(rect.height-46,st.ty*rect.height));
 const mx=st.sx.step(tx,0.32,0.74,dt,0.05);
 const my=st.sy.step(ty,0.32,0.74,dt,0.05);
 const ml=st.lift.step(st.dragging?1:0,0.32,0.64,dt,0.005);

 st.pipe.clear();
 const isRound=p.presetKey==='lens';
 const baseW=isRound?116:172,baseH=isRound?116:74;
 const stretchX=Math.min(18,Math.abs(st.sx.velocity)*0.015);
 const stretchY=Math.min(14,Math.abs(st.sy.velocity)*0.015);
 const lw=(baseW+stretchX-stretchY*0.3)*(1+0.05*st.lift.value);
 const lh=(baseH+stretchY-stretchX*0.3)*(1+0.05*st.lift.value);
 const cr=resolveCorner(lw,lh,isRound?lw*0.5:Math.max(p.radius*1.4,24),true);

 st.pipe.drawGlass(st.sx.value,st.sy.value,lw,lh,dpr,{{
  rx:cr.rx,ry:cr.ry,power:cr.power,
  innerAmt:p.innerAmt,innerH:p.innerH,outerAmt:p.outerAmt,outerH:p.outerH,
  pinch:Math.max(p.pinch,st.lift.value*4.0),pinchW:p.pinchW,
  disp:Math.max(0.16,p.disp),
  magnify:p.magnify+0.06*st.lift.value,
  blurMix:p.blurMix,alpha:1.0,sat:p.sat,
  rim:Math.max(0.75,p.rim),rimW:p.rimW,rimBase:p.rimBase,darkEdge:p.darkEdge,
  innerGlow:p.innerGlow,innerShadow:p.innerShadow,
  brightness:0.04*st.lift.value,isDark:!lastIsLight,
  shadow:0.28,shadowRad:14+6*st.lift.value,shadowY:4+4*st.lift.value,shadowTint:0.75,
  glowX:0,glowY:0,glow:st.lift.value*0.45,glowRad:lw*0.6,
  opticalOnly:false
 }});
 if(mx||my||ml)st.raf=requestAnimationFrame(renderPreview);
 else st.lastTs=0;
}}

function kickPreview(){{
 if(previewState&&!previewState.raf)previewState.raf=requestAnimationFrame(renderPreview);
}}

function mountPreview(container){{
 container.replaceChildren();
 const box=document.createElement('div');box.id='lg-preview-box';
 const sceneCanvas=document.createElement('canvas');sceneCanvas.className='lg-preview-scene';
 const glCanvas=document.createElement('canvas');glCanvas.className='lg-preview-gl';
 box.append(sceneCanvas,glCanvas);container.append(box);
 const bgC=document.createElement('canvas'),pipe=new RustGlassPipeline(glCanvas);
 const st={{
  box,pipe,bgCanvas:bgC,bgCtx:bgC.getContext('2d'),
  sceneCanvas,sceneCtx:sceneCanvas.getContext('2d'),
  tx:0.5,ty:0.5,sx:new Spring(0),sy:new Spring(0),lift:new Spring(0),
  dragging:false,sceneDirty:true,raf:0,lastTs:0,lastBlur:-1,lastAccent:'',lastLight:false
 }};
 previewState=st;
 box.addEventListener('pointerdown',e=>{{
  box.setPointerCapture(e.pointerId);st.dragging=true;
  const r=box.getBoundingClientRect();
  st.tx=(e.clientX-r.left)/r.width;st.ty=(e.clientY-r.top)/r.height;
  kickPreview();
 }});
 box.addEventListener('pointermove',e=>{{
  if(!st.dragging)return;
  const r=box.getBoundingClientRect();
  st.tx=(e.clientX-r.left)/r.width;st.ty=(e.clientY-r.top)/r.height;
  kickPreview();
 }});
 const endDrag=()=>{{if(st.dragging){{st.dragging=false;kickPreview();}}}};
 box.addEventListener('pointerup',endDrag);box.addEventListener('pointercancel',endDrag);
 kickPreview();
}}

window.NegativeLiquidGlass={{
 sync(cfg,isLight){{
  lastCfg=cfg;lastIsLight=!!isLight;
  const enabled=(cfg?.uiStyle==='liquid')&&(cfg?.glassShader!==false)&&!!pipeline.gl;
  active=enabled;stageCanvas.style.display=enabled?'block':'none';
  document.body.classList.toggle('lg-webgl-on',enabled);
  if(enabled)scheduleRender(true);else if(pipeline.gl)pipeline.clear();
  if(previewState){{previewState.sceneDirty=true;kickPreview();}}
 }},
 refresh(){{if(active)scheduleRender(false);kickPreview();}},
 mountPreview
}};
}})();
</script>"#,
        blur_iter = d.blur_iterations,
        shadow_pad = d.shadow_pad,
        refraction = d.refraction,
        chroma = d.chroma,
        edge = d.edge_highlight,
        specular = d.specular,
        fresnel = d.fresnel,
        blur = d.blur_amount,
    )
}
