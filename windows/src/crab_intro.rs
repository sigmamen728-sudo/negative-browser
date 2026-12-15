//! Pure-Rust Pixel-Art First-Launch Animation ("Crab Rising From the Sea")
//! Plays automatically on the user's first launch (!cfg.onboarded) before the
//! onboarding wizard, and can be replayed anytime from Settings.

pub fn shell_bootstrap() -> &'static str {
    r#"<style>
#negCrabIntro{position:fixed;inset:0;z-index:45;display:none;place-items:center;background:radial-gradient(ellipse at 50% 42%,#132038,#080d18 72%,#05070e);color:#fff;overflow:hidden;transition:opacity .48s ease}
#negCrabIntro.show{display:grid;opacity:1}
#negCrabIntro.fade{opacity:0;pointer-events:none}
.crab-stage{display:grid;justify-items:center;gap:18px;padding:24px;text-align:center}
#negCrabCanvas{width:min(640px,88vw);aspect-ratio:16/10;image-rendering:pixelated;image-rendering:crisp-edges;border-radius:18px;border:1px solid rgba(255,255,255,.16);box-shadow:0 28px 90px rgba(0,0,0,.62),0 0 0 1px rgba(96,205,255,.14)}
.crab-title{font:800 clamp(22px,3.2vw,34px)/1.1 "Segoe UI Variable","Segoe UI",sans-serif;letter-spacing:.26em;color:#fff;opacity:0;transform:translateY(8px);transition:opacity .55s ease,transform .55s ease}
.crab-sub{font:500 13px/1.4 "Segoe UI",sans-serif;color:#9cc2e6;letter-spacing:.06em;opacity:0;transform:translateY(6px);transition:opacity .55s ease .15s,transform .55s ease .15s}
#negCrabIntro.reveal .crab-title,#negCrabIntro.reveal .crab-sub{opacity:1;transform:none}
.crab-skip{position:fixed;right:24px;bottom:22px;padding:8px 16px;border-radius:999px;border:1px solid rgba(255,255,255,.22);background:rgba(255,255,255,.08);color:#e2eeff;font-size:12.5px;cursor:pointer;backdrop-filter:blur(10px)}
.crab-skip:hover{background:rgba(255,255,255,.16)}
</style>
<div id="negCrabIntro" aria-hidden="true">
  <div class="crab-stage">
    <canvas id="negCrabCanvas" width="160" height="100"></canvas>
    <div class="crab-title">NEGATIVE</div>
    <div class="crab-sub">Rust ile güçlendirildi · Hoş geldiniz</div>
  </div>
  <button id="negCrabSkip" class="crab-skip" type="button">Geç →</button>
</div>
<script>
(()=>{
const overlay=document.getElementById('negCrabIntro');
const canvas=document.getElementById('negCrabCanvas');
const skipBtn=document.getElementById('negCrabSkip');
const ctx=canvas.getContext('2d');
ctx.imageSmoothingEnabled=false;

/* 24x16 Pixel-Art Rust Crab (2 claw frames + blink) */
const CRAB_OPEN=[
 '....OO............OO....',
 '...OOOO..........OOOO...',
 '..OO..OO........OO..OO..',
 '..OO...O..OOOO..O...OO..',
 '...OO..OOOOOOOOOO..OO...',
 '....OOOOOOOOOOOOOOOO....',
 '...OOOOOOOOOOOOOOOOOO...',
 '..OOOOOOWOOOOOOWOOOOOO..',
 '..OOOOOWKOOOOOWKOOOOOO..',
 '..OOOOOOOOOOOOOOOOOOOO..',
 '...OOOOOOOOOOOOOOOOOO...',
 '....OO..OOOOOOOO..OO....',
 '...OO...O..OO..O...OO...',
 '..OO...OO......OO...OO..',
 '.OO...OO........OO...OO.',
 '........................'
];
const CRAB_SNAP=[
 '.....OO..........OO.....',
 '....OOOO........OOOO....',
 '...OOOOOO......OOOOOO...',
 '...OO..O..OOOO..O..OO...',
 '...OO..OOOOOOOOOO..OO...',
 '....OOOOOOOOOOOOOOOO....',
 '...OOOOOOOOOOOOOOOOOO...',
 '..OOOOOOWOOOOOOWOOOOOO..',
 '..OOOOOWKOOOOOWKOOOOOO..',
 '..OOOOOOOOOOOOOOOOOOOO..',
 '...OOOOOOOOOOOOOOOOOO...',
 '....OO..OOOOOOOO..OO....',
 '...OO...O..OO..O...OO...',
 '..OO...OO......OO...OO..',
 '..O...OO........OO...O..',
 '........................'
];

const STARS=[[14,12],[32,8],[52,18],[76,10],[102,15],[124,9],[144,18],[22,26],[64,24],[114,25],[138,29],[88,19]];
let raf=0,running=false,doneCb=null;

function px(x,y,w,h,c){ctx.fillStyle=c;ctx.fillRect(Math.round(x),Math.round(y),Math.round(w),Math.round(h));}

function drawCrab(cx,cy,frame,blink){
 const sprite=frame?CRAB_SNAP:CRAB_OPEN;
 const x0=Math.round(cx-12),y0=Math.round(cy-8);
 for(let r=0;r<sprite.length;r++){
  const row=sprite[r];
  for(let c=0;c<row.length;c++){
   const ch=row[c];
   if(ch==='.')continue;
   let col='#f95d2b';
   if(ch==='O'){
    col=(r<=4)?'#ff7a3d':(r>=11?'#c93814':((c+r)%5===0?'#ff8d4d':'#f04e23'));
   }else if(ch==='W'){
    col=blink?'#d9411b':'#ffffff';
   }else if(ch==='K'){
    col=blink?'#b32f0f':'#121622';
   }
   px(x0+c,y0+r,1,1,col);
  }
 }
 /* Pixel smile */
 px(x0+10,y0+10,4,1,'#7a1c08');
}

function finish(){
 if(!running)return;
 running=false;
 cancelAnimationFrame(raf);
 overlay.classList.add('fade');
 setTimeout(()=>{
  overlay.classList.remove('show','fade','reveal');
  overlay.setAttribute('aria-hidden','true');
  const cb=doneCb;doneCb=null;
  if(cb)cb();
 },480);
}

skipBtn.onclick=finish;
document.addEventListener('keydown',e=>{if(running&&(e.key==='Escape'||e.key==='Enter'||e.key===' ')){e.preventDefault();finish();}});

function play(onDone){
 if(running)return;
 running=true;doneCb=onDone||null;
 overlay.classList.remove('fade','reveal');
 overlay.classList.add('show');
 overlay.setAttribute('aria-hidden','false');

 const drops=[];
 for(let i=0;i<22;i++){
  const ang=-Math.PI*(0.18+Math.random()*0.64);
  const spd=18+Math.random()*28;
  drops.push({
   x:80+(Math.random()-0.5)*18,
   y:62,
   vx:Math.cos(ang)*spd,
   vy:Math.sin(ang)*spd,
   c:i%3===0?'#e0f7ff':(i%2===0?'#7dd3fc':'#38bdf8')
  });
 }
 const bubbles=[];
 for(let i=0;i<10;i++){
  bubbles.push({x:70+Math.random()*20,y:68+Math.random()*26,spd:14+Math.random()*14,r:i%3===0?2:1});
 }

 const t0=performance.now();
 let splashed=false,revealed=false;

 function step(now){
  if(!running)return;
  const t=(now-t0)/1000;

  /* 1. Pixel Night-to-Horizon Sky */
  px(0,0,160,22,'#0b132b');
  px(0,22,160,18,'#132245');
  px(0,40,160,14,'#1c3563');
  px(0,54,160,12,'#284b82');

  /* Pixel Moon/Glow on horizon */
  px(68,46,24,18,'#355d99');
  px(72,49,16,13,'#4e7ec2');
  px(75,52,10,9,'#86b7f0');

  /* Twinkling Pixel Stars */
  for(let i=0;i<STARS.length;i++){
   const [sx,sy]=STARS[i];
   const tw=Math.sin(t*4+i*1.7)>0.2;
   px(sx,sy,1,1,tw?'#ffffff':'#7aa4d6');
  }

  /* 2. Back Ocean Layer */
  for(let x=0;x<160;x+=2){
   const wy=60+Math.round(Math.sin(x*0.09+t*2.4)*1.6);
   px(x,wy,2,40,'#0f4c75');
   px(x,wy,2,1,'#38bdf8');
  }

  /* 3. Underwater Bubbles before crab emerges (0s..1.1s) */
  if(t<1.25){
   for(const b of bubbles){
    const by=b.y-t*b.spd;
    if(by>59&&by<96)px(b.x+Math.sin(t*6+b.x)*1.5,by,b.r,b.r,'#bae6fd');
   }
  }

  /* 4. Pixel Crab rising out of the sea! */
  let crabY=84;
  if(t<0.75){
   crabY=84;
  }else if(t<1.95){
   const p=(t-0.75)/1.2;
   const ease=1-Math.pow(1-p,3);
   crabY=84-ease*34; /* rises from 84 up to 50 */
   if(p>0.38&&!splashed){splashed=true;}
  }else{
   crabY=50+Math.sin((t-1.95)*4.2)*2.4;
   if(!revealed){revealed=true;overlay.classList.add('reveal');}
  }
  const clawFrame=(t>1.95)?(Math.floor((t-1.95)*4.5)%2):0;
  const blink=(t>2.7&&t<2.85)||(t>3.5&&t<3.62);
  drawCrab(80,crabY,clawFrame,blink);

  /* 5. Splash Droplets when crab breaches water */
  if(splashed&&t<2.6){
   const dt=t-1.2;
   for(const d of drops){
    const dx=d.x+d.vx*dt;
    const dy=d.y+d.vy*dt+36*dt*dt;
    if(dy<72)px(dx,dy,2,2,d.c);
   }
  }

  /* 6. Front Ocean Waves (covers lower part while rising so crab truly emerges from sea) */
  for(let x=0;x<160;x+=2){
   const wy=64+Math.round(Math.sin(x*0.13-t*3.3)*2.2);
   px(x,wy,2,36,'#0b3556');
   if((x+Math.floor(t*14))%10<4)px(x,wy,2,1,'#7dd3fc');
  }
  for(let x=0;x<160;x+=3){
   const wy=74+Math.round(Math.cos(x*0.11+t*2.6)*2.0);
   px(x,wy,3,28,'#07233b');
   if((x+Math.floor(t*10))%15<3)px(x,wy+2,2,1,'#38bdf8');
  }

  if(t>=4.4){finish();return;}
  raf=requestAnimationFrame(step);
 }
 raf=requestAnimationFrame(step);
}

window.NegativeCrabIntro={play};
})();
</script>"#
}
