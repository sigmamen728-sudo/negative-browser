//! Pure-Rust Liquid Glass engine for NEGATIVE Browser (Windows).
//!
//! Owns the optical configuration defaults, Windows DWM Acrylic/Mica backdrop
//! integration, and the GPU WebGL GLSL shader pipeline (rounded-rect SDF,
//! biconvex/dome bevel height field, dual-surface refraction, chromatic
//! aberration, 9-tap separable Gaussian blur, Fresnel reflection, and
//! multi-light Blinn-Phong specular highlights).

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
    pub bevel_mode: u8,
}

pub const DEFAULTS: GlassDefaults = GlassDefaults {
    blur_iterations: 5,
    shadow_pad: 16,
    refraction: 69,
    chroma: 18,
    edge_highlight: 35,
    specular: 40,
    fresnel: 100,
    blur_amount: 22,
    bevel_mode: 0,
};

/// Returns the Rust-generated WebGL Liquid Glass shader runtime block embedded
/// into the native WebView2 shell UI.
pub fn shader_bootstrap() -> String {
    let d = DEFAULTS;
    format!(
        r#"<script>
(()=>{{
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
varying vec2 v_screenUV;
void main(){{
 vec2 total=u_size+vec2(u_pad*2.0);
 v_localPx=a_pos*total;
 vec2 px=u_center+a_pos*total;
 v_screenUV=vec2(px.x/u_res.x,1.0-px.y/u_res.y);
 vec2 ndc=(px/u_res)*2.0-1.0;
 ndc.y=-ndc.y;
 gl_Position=vec4(ndc,0.0,1.0);
}}`;

const FS_GLASS=`
precision highp float;
uniform sampler2D u_bgTex;
uniform sampler2D u_blurTex;
uniform vec2 u_size;
uniform float u_radius;
uniform vec2 u_res;
uniform float u_refract;
uniform float u_chroma;
uniform float u_edgeHL;
uniform float u_spec;
uniform float u_fresnel;
uniform float u_distort;
uniform float u_alpha;
uniform float u_sat;
uniform float u_tint;
uniform float u_zRadius;
uniform float u_brightness;
uniform float u_shadowAlpha;
uniform float u_shadowSpread;
uniform float u_shadowOffY;
uniform float u_bevelMode;
uniform float u_opticalOnly;
varying vec2 v_localPx;
varying vec2 v_screenUV;

float rrSDF(vec2 p,vec2 b,float r){{
 vec2 q=abs(p)-b+vec2(r);
 return min(max(q.x,q.y),0.0)+length(max(q,vec2(0.0)))-r;
}}
float bevelHeight(float d,float zR){{
 if(d<=0.0)return 0.0;
 if(d>=zR)return zR;
 return sqrt(d*(2.0*zR-d));
}}
float hash(vec2 p){{
 return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453);
}}
void main(){{
 vec2 half_=u_size*0.5;
 float r=min(u_radius,min(half_.x,half_.y));
 float sdf=rrSDF(v_localPx,half_,r);

 if(sdf>0.0){{
  float sdfShadow=rrSDF(v_localPx-vec2(0.0,u_shadowOffY),half_,r);
  float d=max(sdfShadow-1.0,0.0);
  float spread=max(u_shadowSpread,1.0);
  float falloff=1.0/(spread*spread);
  float outerShadow=exp(-d*d*falloff)*0.65;
  float contactShadow=exp(-d*0.08/max(spread*0.04,0.01))*0.35;
  float shadow=(outerShadow+contactShadow)*u_shadowAlpha;
  gl_FragColor=vec4(0.0,0.0,0.0,shadow);
  return;
 }}

 float mask=1.0-smoothstep(-1.5,0.5,sdf);
 float maxD=min(half_.x,half_.y);
 float inside=-sdf;
 float edge=smoothstep(maxD*0.35,0.0,inside);

 float zR=max(u_zRadius,4.0);
 float e=2.0;
 float dC=inside;
 float dR=-rrSDF(v_localPx+vec2(e,0.0),half_,r);
 float dL=-rrSDF(v_localPx-vec2(e,0.0),half_,r);
 float dU=-rrSDF(v_localPx+vec2(0.0,e),half_,r);
 float dD=-rrSDF(v_localPx-vec2(0.0,e),half_,r);
 float hC=bevelHeight(dC,zR);
 float hR=bevelHeight(dR,zR);
 float hL=bevelHeight(dL,zR);
 float hU=bevelHeight(dU,zR);
 float hD=bevelHeight(dD,zR);
 vec2 hGrad=vec2(hR-hL,hU-hD)/(2.0*e);
 vec3 N=normalize(vec3(-hGrad,1.0));
 float depth=smoothstep(0.0,zR,inside);

 vec2 pxToUV=vec2(1.0,-1.0)/u_res;
 float ior=1.5;
 float refrPow=1.0-1.0/ior;
 float thickness=hC*2.0;
 float thickNorm=thickness/max(zR*2.0,1.0);
 vec2 refrPx;
 if(u_bevelMode<0.5){{
  vec2 exitRefr=hGrad*refrPow;
  vec2 entryRefr=hGrad*refrPow;
  vec2 throughRefr=entryRefr*thickNorm*0.5;
  refrPx=(exitRefr+entryRefr+throughRefr)*u_refract*30.0;
  vec2 centerDir=-v_localPx/max(half_,vec2(1.0));
  refrPx+=centerDir*u_refract*4.0*depth;
 }}else{{
  refrPx=-v_localPx*u_refract*depth*0.35;
 }}
 vec2 refr=refrPx*pxToUV;

 vec2 ns=v_localPx*0.08;
 vec2 absPxToUV=vec2(1.0)/u_res;
 vec2 micro=(vec2(hash(ns),hash(ns+vec2(37.0)))-0.5)*u_distort*4.0*absPxToUV;

 float caS=u_chroma*18.0*(edge*0.7+0.3)*2.0;
 vec2 caD=N.xy*caS*pxToUV;
 vec2 base=clamp(v_screenUV+refr+micro,vec2(0.002),vec2(0.998));

 vec3 sharp=vec3(
  texture2D(u_bgTex,clamp(base+caD,vec2(0.002),vec2(0.998))).r,
  texture2D(u_bgTex,base).g,
  texture2D(u_bgTex,clamp(base-caD,vec2(0.002),vec2(0.998))).b
 );
 vec3 blur=vec3(
  texture2D(u_blurTex,clamp(base+caD,vec2(0.002),vec2(0.998))).r,
  texture2D(u_blurTex,base).g,
  texture2D(u_blurTex,clamp(base-caD,vec2(0.002),vec2(0.998))).b
 );
 float edgeMix=(1.0-edge*0.15);
 vec3 col=mix(sharp,blur,edgeMix);

 col*=1.0+u_brightness;
 float lum=dot(col,vec3(0.299,0.587,0.114));
 col=mix(vec3(lum),col,1.0+u_sat);
 col=mix(col,col*vec3(0.92,0.95,1.05),u_tint);
 col*=1.0+0.06*depth;

 float fres=pow(1.0-abs(N.z),4.0)*u_fresnel;

 vec3 V=vec3(0.0,0.0,1.0);
 vec3 L1=normalize(vec3(0.4,0.7,1.0));
 vec3 H1=normalize(L1+V);
 float sp1=pow(max(dot(N,H1),0.0),90.0);
 vec3 L2=normalize(vec3(-0.3,-0.5,1.0));
 vec3 H2=normalize(L2+V);
 float sp2=pow(max(dot(N,H2),0.0),50.0)*0.3;
 vec3 L3=normalize(vec3(0.1,0.3,1.0));
 float spB=pow(max(dot(N,L3),0.0),6.0)*0.1;
 vec3 L4=normalize(vec3(0.0,0.9,0.4));
 vec3 H4=normalize(L4+V);
 float sp4=pow(max(dot(N,H4),0.0),120.0)*0.6;
 float totalSpec=(sp1+sp2+spB+sp4)*u_spec;

 float borderWidth=1.5;
 float innerStroke=smoothstep(-borderWidth-1.0,-borderWidth,sdf)*(1.0-smoothstep(-1.0,0.0,sdf));
 float topBias=0.5+0.5*(-v_localPx.y/max(half_.y,1.0));
 innerStroke*=(0.4+0.6*topBias);

 float rim=edge*u_edgeHL*0.22;
 float innerGlow=smoothstep(5.0,0.0,-sdf)*u_edgeHL*0.15;
 float envRefl=(N.y*0.5+0.5)*fres*0.08;

 vec3 fin=col;
 fin+=vec3(totalSpec);
 fin+=vec3(rim+innerGlow);
 fin+=vec3(innerStroke*u_edgeHL*0.55);
 fin+=vec3(envRefl);
 fin=mix(fin,vec3(1.0),fres*0.2);

 if(u_opticalOnly>0.5){{
  float optical=clamp(totalSpec*1.25+innerStroke*u_edgeHL*0.9+rim*0.85+innerGlow*0.75+fres*0.42+edge*u_chroma*0.45,0.0,0.92);
  float a=mask*clamp(max(u_alpha,optical),0.0,0.96);
  gl_FragColor=vec4(fin,a);
 }}else{{
  gl_FragColor=vec4(fin,mask*u_alpha);
 }}
}}`;

const BLUR_ITERATIONS={blur_iter};
const SHADOW_PAD={shadow_pad};

function compileShader(gl,type,src){{
 const s=gl.createShader(type);
 gl.shaderSource(s,src);
 gl.compileShader(s);
 if(!gl.getShaderParameter(s,gl.COMPILE_STATUS)){{gl.deleteShader(s);return null;}}
 return s;
}}
function linkProgram(gl,vs,fs){{
 const v=compileShader(gl,gl.VERTEX_SHADER,vs);
 const f=compileShader(gl,gl.FRAGMENT_SHADER,fs);
 if(!v||!f)return null;
 const p=gl.createProgram();
 gl.attachShader(p,v);gl.attachShader(p,f);gl.linkProgram(p);
 gl.deleteShader(v);gl.deleteShader(f);
 if(!gl.getProgramParameter(p,gl.LINK_STATUS)){{gl.deleteProgram(p);return null;}}
 return p;
}}
function makeFBO(gl,w,h){{
 const tex=gl.createTexture();
 gl.bindTexture(gl.TEXTURE_2D,tex);
 gl.texImage2D(gl.TEXTURE_2D,0,gl.RGBA,w,h,0,gl.RGBA,gl.UNSIGNED_BYTE,null);
 gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MIN_FILTER,gl.LINEAR);
 gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_MAG_FILTER,gl.LINEAR);
 gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_WRAP_S,gl.CLAMP_TO_EDGE);
 gl.texParameteri(gl.TEXTURE_2D,gl.TEXTURE_WRAP_T,gl.CLAMP_TO_EDGE);
 const fbo=gl.createFramebuffer();
 gl.bindFramebuffer(gl.FRAMEBUFFER,fbo);
 gl.framebufferTexture2D(gl.FRAMEBUFFER,gl.COLOR_ATTACHMENT0,gl.TEXTURE_2D,tex,0);
 gl.bindFramebuffer(gl.FRAMEBUFFER,null);
 return {{fbo,tex,w,h}};
}}
function freeFBO(gl,o){{if(!o)return;gl.deleteFramebuffer(o.fbo);gl.deleteTexture(o.tex);}}

class WebGLGlassPipeline{{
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
   'u_bgTex','u_blurTex','u_center','u_size','u_radius','u_res','u_pad',
   'u_refract','u_chroma','u_edgeHL','u_spec','u_fresnel','u_distort',
   'u_alpha','u_sat','u_tint','u_zRadius','u_brightness',
   'u_shadowAlpha','u_shadowSpread','u_shadowOffY','u_bevelMode','u_opticalOnly'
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
   const spread=blurAmount*2.4;gl.useProgram(this.blurP);gl.uniform1i(this.blurU.u_tex,0);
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
 drawPanel(cx,cy,pw,ph,dpr,opts){{
  if(!this.gl||!this.fboBg)return;const gl=this.gl;
  gl.enable(gl.BLEND);gl.blendFunc(gl.SRC_ALPHA,gl.ONE_MINUS_SRC_ALPHA);
  gl.useProgram(this.glassP);
  gl.activeTexture(gl.TEXTURE0);gl.bindTexture(gl.TEXTURE_2D,this.fboBg.tex);gl.uniform1i(this.glassU.u_bgTex,0);
  gl.activeTexture(gl.TEXTURE1);gl.bindTexture(gl.TEXTURE_2D,this.fboBlurA.tex);gl.uniform1i(this.glassU.u_blurTex,1);
  gl.bindFramebuffer(gl.FRAMEBUFFER,null);gl.viewport(0,0,this.w,this.h);
  gl.uniform2f(this.glassU.u_res,this.w,this.h);
  gl.uniform2f(this.glassU.u_center,cx*dpr,cy*dpr);
  gl.uniform2f(this.glassU.u_size,pw*dpr,ph*dpr);
  gl.uniform1f(this.glassU.u_radius,opts.cornerRadius*dpr);
  gl.uniform1f(this.glassU.u_pad,SHADOW_PAD*dpr);
  gl.uniform1f(this.glassU.u_refract,opts.refraction);
  gl.uniform1f(this.glassU.u_chroma,opts.chromAberration);
  gl.uniform1f(this.glassU.u_edgeHL,opts.edgeHighlight);
  gl.uniform1f(this.glassU.u_spec,opts.specular);
  gl.uniform1f(this.glassU.u_fresnel,opts.fresnel);
  gl.uniform1f(this.glassU.u_distort,opts.distortion||0);
  gl.uniform1f(this.glassU.u_alpha,opts.opacity);
  gl.uniform1f(this.glassU.u_sat,opts.saturation||0.12);
  gl.uniform1f(this.glassU.u_tint,opts.tintStrength||0.15);
  gl.uniform1f(this.glassU.u_zRadius,opts.zRadius*dpr);
  gl.uniform1f(this.glassU.u_brightness,opts.brightness||0);
  gl.uniform1f(this.glassU.u_shadowAlpha,opts.shadowOpacity);
  gl.uniform1f(this.glassU.u_shadowSpread,opts.shadowSpread*dpr);
  gl.uniform1f(this.glassU.u_shadowOffY,opts.shadowOffsetY*dpr);
  gl.uniform1f(this.glassU.u_bevelMode,opts.bevelMode||0);
  gl.uniform1f(this.glassU.u_opticalOnly,opts.opticalOnly?1:0);
  this._drawQuad(this.glassP,this.panelBuf);gl.disable(gl.BLEND);
 }}
}}

const stageCanvas=document.createElement('canvas');
stageCanvas.id='lg-webgl-stage';
stageCanvas.setAttribute('aria-hidden','true');
document.body.prepend(stageCanvas);

const bgCanvas=document.createElement('canvas');
const bgCtx=bgCanvas.getContext('2d');
const pipeline=new WebGLGlassPipeline(stageCanvas);

let active=false,dirtyBackdrop=true,rafId=0,lastCfg=null,lastIsLight=false,hoverEl=null,pressEl=null;

function readCssColor(prop,fallback){{
 const v=getComputedStyle(document.body).getPropertyValue(prop).trim()||getComputedStyle(document.documentElement).getPropertyValue(prop).trim();
 return v||fallback;
}}
function paintAmbientBackdrop(w,h){{
 bgCanvas.width=w;bgCanvas.height=h;
 const accent=readCssColor('--accent','#bbaaff');
 const canvasCol=readCssColor('--canvas',lastIsLight?'#eef2f8':'#111218');
 const surfaceCol=readCssColor('--surface',lastIsLight?'#ffffff':'#1e202b');
 bgCtx.clearRect(0,0,w,h);
 const gBase=bgCtx.createLinearGradient(0,0,w,h);
 if(lastIsLight){{gBase.addColorStop(0,'#f6f8fc');gBase.addColorStop(0.5,canvasCol);gBase.addColorStop(1,'#e4ebf6');}}
 else{{gBase.addColorStop(0,'#0e1018');gBase.addColorStop(0.5,canvasCol);gBase.addColorStop(1,'#161926');}}
 bgCtx.fillStyle=gBase;bgCtx.fillRect(0,0,w,h);
 const blobs=[
  [w*0.22,h*0.16,Math.max(w,h)*0.42,accent,lastIsLight?0.28:0.32],
  [w*0.80,h*0.24,Math.max(w,h)*0.38,lastIsLight?'#7cc4ff':'#5374ff',lastIsLight?0.24:0.24],
  [w*0.52,h*0.78,Math.max(w,h)*0.45,accent,lastIsLight?0.20:0.22],
  [w*0.14,h*0.76,Math.max(w,h)*0.30,surfaceCol,0.35]
 ];
 for(const [x,y,r,col,alpha] of blobs){{
  bgCtx.save();bgCtx.globalAlpha=alpha;
  const rg=bgCtx.createRadialGradient(x,y,0,x,y,r);rg.addColorStop(0,col);rg.addColorStop(1,'transparent');
  bgCtx.fillStyle=rg;bgCtx.fillRect(0,0,w,h);bgCtx.restore();
 }}
 bgCtx.save();bgCtx.globalAlpha=lastIsLight?0.22:0.12;
 bgCtx.strokeStyle=lastIsLight?'#ffffff':'#dfe8ff';bgCtx.lineWidth=Math.max(2,w*0.004);
 for(let i=-2;i<7;i++){{bgCtx.beginPath();bgCtx.moveTo(i*w*0.22,0);bgCtx.lineTo(i*w*0.22+h*0.45,h);bgCtx.stroke();}}
 bgCtx.restore();
}}
function collectGlassTargets(){{
 const list=[],centerOpen=document.body.classList.contains('center-open');
 const selectors=centerOpen?['.tab.active','nav form.addr','#ramButton','#rail button.on']:['.tab.active','nav form.addr','#ramButton','.hero .search','.links button','.toolshelf button','#stats div'];
 for(const sel of selectors){{
  document.querySelectorAll(sel).forEach(el=>{{
   if(!el||el.hidden||el.closest('[hidden]'))return;
   const r=el.getBoundingClientRect();
   if(r.width<16||r.height<16||r.bottom<0||r.top>window.innerHeight||r.right<0||r.left>window.innerWidth)return;
   const cs=getComputedStyle(el);
   if(cs.visibility==='hidden'||cs.display==='none'||parseFloat(cs.opacity)<0.05)return;
   list.push({{el,r,br:parseFloat(cs.borderTopLeftRadius)||14}});
  }});
 }}
 return list;
}}
function getShaderParams(cfg){{
 const c=cfg||{{}};
 const num=(v,d,lo,hi)=>{{const n=Number(v);return Number.isFinite(n)?Math.max(lo,Math.min(hi,n)):d}};
 return {{
  refraction:num(c.glassRefraction,{refraction},0,150)/100,
  chromAberration:num(c.glassChroma,{chroma},0,100)/100,
  edgeHighlight:num(c.glassEdge,{edge},0,100)/100,
  specular:num(c.glassSpecular,{specular},0,100)/100,
  fresnel:num(c.glassFresnel,{fresnel},0,150)/100,
  blurAmount:num(c.glassBlur,{blur},0,100)/100,
  bevelMode:Number(c.glassBevel)===1?1:{bevel},
  opacity:Math.max(0.08,Math.min(0.68,(num(c.glassOpacity,12,0,75)+8)/100)),
  radius:num(c.glassRadius,14,0,24)
 }};
}}
function renderStage(){{
 rafId=0;if(!active||!pipeline.gl)return;
 const dpr=Math.min(window.devicePixelRatio||1,2);
 const cw=Math.max(1,Math.round(window.innerWidth*dpr)),ch=Math.max(1,Math.round(window.innerHeight*dpr));
 const p=getShaderParams(lastCfg);
 if(pipeline.w!==cw||pipeline.h!==ch){{pipeline.ensureSize(cw,ch);dirtyBackdrop=true;}}
 if(dirtyBackdrop){{paintAmbientBackdrop(cw,ch);pipeline.uploadBackdrop(bgCanvas,p.blurAmount);dirtyBackdrop=false;}}
 pipeline.clear();
 for(const t of collectGlassTargets()){{
  const hovered=hoverEl&&t.el===hoverEl,pressed=pressEl&&t.el===pressEl;
  const zRad=Math.min(t.r.height*0.48,Math.max(8,t.br*0.95))*(pressed?0.62:1.0);
  pipeline.drawPanel(t.r.left+t.r.width*0.5,t.r.top+t.r.height*0.5,t.r.width,t.r.height,dpr,{{
   cornerRadius:Math.min(t.br,Math.min(t.r.width,t.r.height)*0.5),zRadius:zRad,
   refraction:p.refraction*(pressed?0.72:1.0),chromAberration:p.chromAberration,
   edgeHighlight:p.edgeHighlight*(hovered?1.25:1.0),specular:p.specular*(hovered?1.25:1.0),
   fresnel:p.fresnel,distortion:0,opacity:p.opacity,saturation:0.14,
   tintStrength:lastIsLight?0.08:0.18,brightness:hovered?0.08:(pressed?-0.04:0),
   shadowOpacity:lastIsLight?0.16:0.32,shadowSpread:pressed?6:11,shadowOffsetY:pressed?0.5:2,
   bevelMode:p.bevelMode,opticalOnly:true
  }});
 }}
}}
function scheduleRender(backdropDirty=false){{
 if(backdropDirty)dirtyBackdrop=true;
 if(!active||rafId)return;
 rafId=requestAnimationFrame(renderStage);
}}
window.addEventListener('resize',()=>scheduleRender(true),{{passive:true}});
document.addEventListener('scroll',()=>scheduleRender(false),{{passive:true,capture:true}});
document.addEventListener('pointermove',e=>{{
 if(!active)return;
 const t=e.target&&e.target.closest?e.target.closest('.tab.active,nav form.addr,#ramButton,.hero .search,.links button,.toolshelf button,#rail button.on'):null;
 if(t!==hoverEl){{hoverEl=t;scheduleRender(false);}}
}},{{passive:true}});
document.addEventListener('pointerdown',e=>{{
 if(!active)return;
 const t=e.target&&e.target.closest?e.target.closest('.tab.active,.links button,.toolshelf button,#rail button.on'):null;
 if(t!==pressEl){{pressEl=t;scheduleRender(false);}}
}},{{passive:true}});
document.addEventListener('pointerup',()=>{{if(pressEl){{pressEl=null;scheduleRender(false);}}}},{{passive:true}});

const mo=new MutationObserver(()=>scheduleRender(false));
mo.observe(document.body,{{attributes:true,attributeFilter:['class','data-style','data-theme'],subtree:false}});
const mainEl=document.querySelector('main');
if(mainEl)mo.observe(mainEl,{{attributes:true,attributeFilter:['hidden'],childList:true,subtree:true}});
const tabsEl=document.querySelector('#tabs');
if(tabsEl)mo.observe(tabsEl,{{attributes:true,attributeFilter:['class'],childList:true,subtree:true}});

let previewState=null;
function paintPreviewScene(ctx,w,h,accent,isLight){{
 const g=ctx.createLinearGradient(0,0,w,h);
 if(isLight){{g.addColorStop(0,'#dbeafe');g.addColorStop(0.45,'#fce7f3');g.addColorStop(1,'#e0f2fe');}}
 else{{g.addColorStop(0,'#111827');g.addColorStop(0.5,'#1e1b4b');g.addColorStop(1,'#0f172a');}}
 ctx.fillStyle=g;ctx.fillRect(0,0,w,h);
 for(const [x,y,r,c,a] of [[w*0.18,h*0.30,h*0.48,accent,0.75],[w*0.82,h*0.26,h*0.42,'#38bdf8',0.65],[w*0.54,h*0.85,h*0.45,'#f472b6',0.55],[w*0.32,h*0.74,h*0.30,'#34d399',0.50]]){{
  ctx.save();ctx.globalAlpha=a;const rg=ctx.createRadialGradient(x,y,0,x,y,r);rg.addColorStop(0,c);rg.addColorStop(1,'transparent');
  ctx.fillStyle=rg;ctx.fillRect(0,0,w,h);ctx.restore();
 }}
 ctx.save();ctx.strokeStyle=isLight?'rgba(15,23,42,0.12)':'rgba(255,255,255,0.12)';ctx.lineWidth=1;
 const step=Math.max(18,Math.round(h*0.14));
 for(let x=step;x<w;x+=step){{ctx.beginPath();ctx.moveTo(x,0);ctx.lineTo(x,h);ctx.stroke()}}
 for(let y=step;y<h;y+=step){{ctx.beginPath();ctx.moveTo(0,y);ctx.lineTo(w,y);ctx.stroke()}}
 ctx.fillStyle=isLight?'rgba(15,23,42,0.85)':'rgba(255,255,255,0.92)';
 ctx.font=`700 ${{Math.round(h*0.26)}}px "Segoe UI Variable","Segoe UI",sans-serif`;
 ctx.textAlign='center';ctx.textBaseline='middle';ctx.fillText('NEGATIVE',w*0.5,h*0.44);
 ctx.fillStyle=isLight?'rgba(15,23,42,0.58)':'rgba(226,232,240,0.72)';
 ctx.font=`500 ${{Math.round(h*0.105)}}px "Segoe UI Variable","Segoe UI",sans-serif`;
 ctx.fillText('WebGL Liquid Glass · Merceği sürükleyin',w*0.5,h*0.72);ctx.restore();
}}
function renderPreview(){{
 if(!previewState||!previewState.pipe.gl)return;
 if(!document.body.contains(previewState.box)){{previewState=null;return}}
 const st=previewState,rect=st.box.getBoundingClientRect();
 if(rect.width<20||rect.height<20)return;
 const dpr=Math.min(window.devicePixelRatio||1,2),cw=Math.round(rect.width*dpr),ch=Math.round(rect.height*dpr);
 const p=getShaderParams(lastCfg),accent=readCssColor('--accent','#bbaaff');
 if(st.pipe.w!==cw||st.pipe.h!==ch){{st.pipe.ensureSize(cw,ch);st.bgCanvas.width=cw;st.bgCanvas.height=ch;st.sceneCanvas.width=cw;st.sceneCanvas.height=ch;st.sceneDirty=true;}}
 if(st.sceneDirty||st.lastBlur!==p.blurAmount||st.lastAccent!==accent||st.lastLight!==lastIsLight){{
  paintPreviewScene(st.bgCtx,cw,ch,accent,lastIsLight);
  st.sceneCtx.clearRect(0,0,cw,ch);st.sceneCtx.drawImage(st.bgCanvas,0,0);
  st.pipe.uploadBackdrop(st.bgCanvas,p.blurAmount);
  st.sceneDirty=false;st.lastBlur=p.blurAmount;st.lastAccent=accent;st.lastLight=lastIsLight;
 }}
 st.pipe.clear();
 const lensW=p.bevelMode===1?118:164,lensH=p.bevelMode===1?118:72;
 const lx=Math.max(lensW*0.5+10,Math.min(rect.width-lensW*0.5-10,st.x*rect.width));
 const ly=Math.max(lensH*0.5+10,Math.min(rect.height-lensH*0.5-10,st.y*rect.height));
 st.pipe.drawPanel(lx,ly,lensW,lensH,dpr,{{
  cornerRadius:p.bevelMode===1?lensW*0.5:Math.min(lensH*0.5,Math.max(p.radius*1.4,24)),
  zRadius:p.bevelMode===1?lensW*0.5:Math.min(lensH*0.48,30),
  refraction:p.refraction,chromAberration:p.chromAberration,
  edgeHighlight:Math.max(0.18,p.edgeHighlight),specular:Math.max(0.22,p.specular),
  fresnel:p.fresnel,distortion:0,opacity:1.0,saturation:0.15,tintStrength:0.12,
  brightness:st.dragging?0.05:0,shadowOpacity:0.35,shadowSpread:12,shadowOffsetY:3,
  bevelMode:p.bevelMode,opticalOnly:false
 }});
}}
function mountPreview(container){{
 container.replaceChildren();
 const box=document.createElement('div');box.id='lg-preview-box';
 const sceneCanvas=document.createElement('canvas');sceneCanvas.className='lg-preview-scene';
 const glCanvas=document.createElement('canvas');glCanvas.className='lg-preview-gl';
 box.append(sceneCanvas,glCanvas);container.append(box);
 const bgC=document.createElement('canvas'),pipe=new WebGLGlassPipeline(glCanvas);
 const st={{box,pipe,bgCanvas:bgC,bgCtx:bgC.getContext('2d'),sceneCanvas,sceneCtx:sceneCanvas.getContext('2d'),x:0.5,y:0.5,dragging:false,sceneDirty:true,lastBlur:-1,lastAccent:'',lastLight:false}};
 previewState=st;
 box.addEventListener('pointerdown',e=>{{box.setPointerCapture(e.pointerId);st.dragging=true;const r=box.getBoundingClientRect();st.x=Math.max(0.08,Math.min(0.92,(e.clientX-r.left)/r.width));st.y=Math.max(0.15,Math.min(0.85,(e.clientY-r.top)/r.height));renderPreview();}});
 box.addEventListener('pointermove',e=>{{if(!st.dragging)return;const r=box.getBoundingClientRect();st.x=Math.max(0.08,Math.min(0.92,(e.clientX-r.left)/r.width));st.y=Math.max(0.15,Math.min(0.85,(e.clientY-r.top)/r.height));requestAnimationFrame(renderPreview);}});
 const endDrag=()=>{{if(st.dragging){{st.dragging=false;renderPreview();}}}};
 box.addEventListener('pointerup',endDrag);box.addEventListener('pointercancel',endDrag);
 requestAnimationFrame(renderPreview);
}}

window.NegativeLiquidGlass={{
 sync(cfg,isLight){{
  lastCfg=cfg;lastIsLight=!!isLight;
  const enabled=(cfg?.uiStyle==='liquid')&&(cfg?.glassShader!==false)&&!!pipeline.gl;
  active=enabled;stageCanvas.style.display=enabled?'block':'none';
  document.body.classList.toggle('lg-webgl-on',enabled);
  if(enabled)scheduleRender(true);else if(pipeline.gl)pipeline.clear();
  if(previewState)requestAnimationFrame(renderPreview);
 }},
 refresh(){{if(active)scheduleRender(false);if(previewState)requestAnimationFrame(renderPreview);}},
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
        bevel = d.bevel_mode,
    )
}
