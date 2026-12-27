/* Photo mode: list of photos, size, filters, format and the conversion of the whole list as one job in the queue.
   Loaded before the main script, whose helpers ($, S, api, I, slider…) are used only later, when something is shown. */
const PH=(()=>{
const RAW=/\.(arw|nef|cr2|cr3|raf|orf|rw2|pef|dng|srw|nrw|arq)$/i;
let LIST=[],ROOT='',NAME='',cur=0,on=false,HAVE_ALL=true,HAVE_AI=true,HAVE_FF=true,run=0,shot=null;
const DEF={size:'keep',by:'res',down:1920,up:7680,pdown:50,pup:200,how:'ai',crop:'none',noise:'off',st:90,sharp:'off',amount:50,rad:12,light:0,col:0,zoom:'full',
  fmt:'jpg',q:88,aim:'q',mb:5,meta:true,nogps:false,rights:'leave',author:'',copy:'',prof:'src',sub:true,named:false,sized:false,dir:'',
  lens:'auto',pick:'',focal:35,bend:true,dark:true,edge:true};
let P={...DEF};try{P={...DEF,...JSON.parse(localStorage.getItem('hbm-photo'))}}catch{}
const save=()=>localStorage.setItem('hbm-photo',JSON.stringify(P));
// x.own holds the filters of a photo that has its own. its() runs f with them, at() is where a changed setting belongs
const FILT=['noise','st','sharp','amount','rad','light','col','lens','pick','focal','bend','dark','edge'];
const its=(x,f)=>x?.own?as({...P,...x.own},NAME,f):f(),at=k=>FILT.includes(k)&&now()?.own||P;
const U={tab:'basic',sel:{size:'scale',filt:'noise',fmt:'fmt'}};
const FMT={jpg:['JPEG','Otevře všechno',.34,'Nejběžnější formát. Když nevíš, komu fotku posíláš, vyber tenhle.'],
  heic:['HEIC','Kodek HEVC, menší soubory',.2,'Formát z iPhonů. Windows na něj může chtít doplněk z obchodu.'],
  avif:['AVIF','Kodek AV1, nejmenší soubory',.17,'Umí ho všechny dnešní prohlížeče, některé starší programy ne. Ukládá se pomaleji.'],
  webp:['WebP','Na webové stránky',.22,''],jxl:['JPEG XL','Nejlepší na archiv',.24,'Malý a kvalitní, ale zatím ho otevře málo programů.'],
  png:['PNG','Umí průhlednost',2,''],tif:['TIFF 16-bit','Pro Lightroom a Photoshop',5.5,'Zachová co nejvíc z RAWu, soubory jsou ale velké.'],
  dng:['DNG','Jako RAW pro Lightroom',6,'Otevřený formát pro RAW. Fotka je v něm už vyvolaná, takže přepálená místa z něj zachráníš hůř než z původního RAWu. Ten si nech. Soubory jsou velké.']};
// what makes a TIFF with linear light a DNG: its colours are plain sRGB and nothing is added to the contrast
const DNG=['-DNGVersion=1.4.0.0','-DNGBackwardVersion=1.1.0.0','-UniqueCameraModel=HandBrake Modern linear sRGB','-PhotometricInterpretation#=34892','-SubfileType#=0','-CalibrationIlluminant1#=21',
  '-ColorMatrix1=3.2406 -1.5372 -0.4986 -0.9689 1.8758 0.0415 0.0557 -0.204 1.057','-AsShotNeutral=1 1 1','-BaselineExposure=0','-ProfileName=Linear','-ProfileToneCurve=0 0 1 1','-DefaultBlackRender#=1','-WhitePoint=','-PrimaryChromaticities='];
const lossless=()=>['png','tif','dng'].includes(P.fmt);
// a limit for the size of each file instead of a quality; the best quality that fits is searched for in photo.rs
const capped=()=>P.aim==='mb'&&!lossless(),LOW=40,HIGH=95,crf=q=>Math.round(11+(100-q)*.6);
const grade=()=>lossless()?tr('bez ztráty'):capped()?tr('nejvýš')+' '+mbs(P.mb):tr('kvalita')+' '+P.q;
const RATIO=['1 : 1','4 : 5','3 : 2','16 : 9','9 : 16'];
const HOWUP={lanczos:['Lanczos','Rychlé a ostré','Spočítá nové body z okolních. Nic si nevymýšlí, ale detaily nepřibydou. Hodí se na malé zvětšení.',[1,0,1]],
  soft:['Bikubicky','Rychlé a jemnější','Podobné jako Lanczos, jen měkčí. Kolem hran nedělá světlé obrysy.',[1,0,1]],
  point:['Bez vyhlazení','Pro pixelovou grafiku','Každý bod se jen zvětší na čtvereček. Na fotky se nehodí.',[1,0,1]],
  ai:['AI','Nejvíc detailů','Model Real-ESRGAN. Umí opravit i mírné rozmazání a stopy po JPEG. Detaily si domýšlí, u obličejů a textu to může být poznat.',[1,3,2]]};
const NOISE={off:['Vypnuto',''],fast:['Rychlé','Stačí skoro vždy','Model SCUNet běží přímo v počítači, nic se neposílá na internet.',[1,3,1]],
  best:['Nejvyšší kvalita','Čtyřikrát pomalejší','Fotku spočítá čtyřikrát, pokaždé jinak otočenou, a výsledky zprůměruje. Rozdíl je jen malý.',[1,3,1]]};
const SHARP={off:['Vypnuto',''],unsharp:['Unsharp','Zvýrazní hrany','Porovná fotku s její rozmazanou kopií a přidá kontrast tam, kde se liší. Nejběžnější způsob, používá ho i Photoshop.',[1,0,1]],
  lap:['Lapsharp','Jemné detaily','Zvýrazní drobné struktury, třeba listí nebo látku. Rychleji ale vytáhne i šum.',[1,0,1]]};
const LENS={off:['Vypnuto',''],auto:['Automaticky','Podle foťáku a objektivu','U RAWu ze Sony se vezmou údaje, které uložil foťák, u ostatních se objektiv najde v databázi Lensfun. JPEG obvykle narovná už foťák, tak zůstane, jak je.'],
  pick:['Vybrat ručně','Z databáze 1 580 objektivů','Vybraný objektiv se použije i na JPEG. Pokud je JPEG už narovnaný z foťáku, prohnul by se na druhou stranu.']};
const fotek=n=>n+(n===1?' fotka':n>1&&n<5?' fotky':' fotek'),fotky=n=>n===1?'1 fotku':fotek(n);
const now=()=>LIST[cur],goTo=i=>{cur=i;U.find=undefined;render()},picked=()=>LIST.filter(x=>x.on),mb=b=>size(b/1e3);

/* ---------- opening ---------- */
function open(r){
  if(!r)return;
  if(!r.files.length){toast('Ve složce není žádná fotka');return}
  LIST=r.files.map((f,i)=>({path:f.path,size:f.size,i,on:true,rot:0,tilt:0,name:f.path.split(/[\\/]/).pop(),sub:f.path.slice(r.root.length).replace(/^[\\/]/,'').replace(/[^\\/]*$/,'')}));
  ROOT=r.root;NAME=r.name;cur=0;U.find=undefined;shot=null;mode(true);U.tab='basic';
  log(`Fotky: ${LIST.length} ze složky ${NAME}`);toast('Načteno: '+fotek(LIST.length));render();
}
function mode(to){
  closePop();if(on===to)return;on=to;UI.photo=to;saveUI();
  if(!S.enc)buildStrip();
}
const ask=k=>api({file:'photofiles',folder:'photofolder'}[k]).then(open).catch(e=>toast(e.message));
async function check(){
  const r=await api('have',{list:['magick/magick.exe','exiftool/perl.exe','onnxruntime.dll','scunet.onnx','esrgan.onnx'].map(f=>'photo/'+f).concat('ffmpeg.exe')});
  HAVE_ALL=r[0]&&r[1];HAVE_AI=r[2]&&r[3]&&r[4];HAVE_FF=r[5];on=!!UI.photo;
}
// deleted after copying: leaving them out of the copy did not work, the location stayed in the photo
const PLACE=['GPS:all','XMP:GPS*','XMP-exif:GPS*','XMP:Location*','XMP:City','XMP:State','XMP:Country*','IPTC:City','IPTC:Sub-location','IPTC:Province-State','IPTC:Country*'].map(t=>`-${t}=`);
// tags with the author and the copyright; the first three of each are written, in the groups INTO
const WHO={author:['Artist','Creator','By-line','XPAuthor','Photographer','Author'],copy:['Copyright','Rights','CopyrightNotice','Rights-*']},INTO=['EXIF','XMP-dc','IPTC'];
const TAGS=['-j','-d','%d. %m. %Y, %H:%M','-Make','-Model','-LensModel','-LensID','-FocalLengthIn35mmFormat','-ISO','-ExposureTime','-FNumber','-FocalLength','-DateTimeOriginal','-Orientation#','-ColorSpace','-ICC_Profile:ProfileDescription','-BitsPerSample#','-BitDepth#','-GPSPosition',...Object.values(WHO).flat().map(t=>'-'+t),'--IFD1:Artist','--IFD1:Copyright',...['Distortion','ChromaticAberration','Vignetting'].map(t=>`-SubIFD:${t}CorrParams`)];
const info=x=>x.asked??=loadLenses().then(()=>api('photoinfo',{path:x.path,args:TAGS})).then(r=>{
  const [w,h]=r.size;x.info=r;[x.w,x.h]=r.turned?[h,w]:[w,h]}).catch(e=>{x.bad=e.message});
// at most four pictures at once, those on screen first
let busy=0;const line=[];
function thumb(x,side){
  const k='t'+side;if(x[k])return Promise.resolve(x[k]);
  return x[k+'p']??=new Promise((ok,no)=>{line.unshift([x,side,ok,no]);pump()}).then(u=>x[k]=u);
}
function pump(){
  while(busy<4&&line.length){const [x,side,ok,no]=line.shift();busy++;
    api('photothumb',{path:x.path,side}).then(ok,no).finally(()=>{busy--;pump()})}
}
const seen=new IntersectionObserver(es=>{for(const e of es)if(e.isIntersecting){seen.unobserve(e.target);const im=e.target;thumb(LIST[+im.dataset.th],160).then(u=>im.src=u).catch(()=>im.classList.add('bad'))}},{rootMargin:'200px'});

/* ---------- size ---------- */
const upright=x=>x.rot%180?[x.h,x.w]:[x.w,x.h];
// a straightened photo keeps the largest middle part of the same shape without empty corners, three points inside the edges, which is how far the filter reaches
function turned(x){
  const [w,h]=upright(x);if(!x.tilt||!w)return [w,h];
  const a=Math.abs(x.tilt)*Math.PI/180,c=Math.cos(a),s=Math.sin(a),l=Math.min(w,h),n=Math.max(1,Math.floor(l*Math.min((w-6)/(w*c+h*s),(h-6)/(w*s+h*c))));
  return [Math.max(1,Math.round(n*w/l)),Math.max(1,Math.round(n*h/l))];
}
// the crop of a photo as parts of its width and height; every photo keeps its own place
function box(x=now()){
  const [w,h]=turned(x);if(P.crop==='none'||!w)return {x:0,y:0,w:1,h:1};
  const key=P.crop+x.rot;if(x.box?.key===key)return x.box;
  let W=.8,H=.8;if(P.crop!=='free'){const [a,b]=P.crop.split(' : ').map(Number),k=a/b/(w/h);W=Math.min(1,k);H=Math.min(1,1/k)}
  return x.box={x:(1-W)/2,y:(1-H)/2,w:W,h:H,key};
}
function dims(x=now()){
  const [ow,oh]=turned(x),b=box(x);let w=Math.max(1,Math.round(ow*b.w)),h=Math.max(1,Math.round(oh*b.h)),k=1;
  if(x.tilt&&P.crop==='1 : 1')w=h=Math.min(w,h); // the sides of a straightened photo are rounded, a square must stay one
  const l=Math.max(w,h);
  if(P.size==='down')k=P.by==='pct'?P.pdown/100:Math.min(1,P.down/l);
  if(P.size==='up')k=P.by==='pct'?P.pup/100:Math.max(1,P.up/l);
  return {ow,oh,x:Math.min(ow-w,Math.round(ow*b.x)),y:Math.min(oh-h,Math.round(oh*b.y)),w,h,W:Math.max(1,Math.round(w*k)),H:Math.max(1,Math.round(h*k)),k};
}

/* ---------- lens ---------- */
// The numbers for the lens come from the camera (Sony stores them in the RAW) or from the Lensfun database.
let DB={cameras:[],lenses:[]},asked;
const loadLenses=()=>asked??=fetch('lenses.json').then(r=>r.json()).then(d=>{DB=d}).catch(()=>{});
const REACH=1.25,STEPS=Array.from({length:81},(_,i)=>i/80*REACH); // from the middle of the photo past its corner
const parts=s=>[...new Set(s.toLowerCase().replace(/f\/(?=\d)/g,'f').replace(/([a-z])(\d[\d.-]*mm)/g,'$1 $2').replace(/mm(?=f\d)/g,'mm ').split(/[\s()|\/,]+/).filter(Boolean))];
const plain=s=>String(s||'').toLowerCase().replace(/^(sony|canon|nikon corporation|nikon|fujifilm|panasonic|olympus|om digital solutions|pentax|ricoh|leica|samsung|sigma) /,'').trim();
const camera=i=>DB.cameras.find(c=>c[1].some(n=>plain(n)===plain(i.Model)));
// the most similar name with the same focal lengths and brightness
function match(i){
  const cam=camera(i),name=String(i.LensModel||i.LensID||''),want=parts(name),mm=want.find(t=>/^\d[\d.-]*mm$/.test(t)),f=want.find(t=>/^f\d/.test(t))?.match(/^f[\d.-]+/)[0];
  if(!mm){const own=cam&&DB.lenses.filter(l=>l.m.includes(cam[2]));return own?.length===1?own[0]:null} // compact cameras have one lens
  let best=null,top=.5;
  for(const l of DB.lenses)for(const n of l.n){
    const have=parts(n);if(!have.includes(mm)||f&&!have.some(t=>t.match(/^f[\d.-]+/)?.[0]===f))continue;
    const s=2*want.filter(t=>have.includes(t)).length/(want.length+have.length)+(cam&&l.m.includes(cam[2])?.3:0);
    if(s>top){top=s;best=l}}
  return best;
}
// value at v between the two nearest measurements, sorted by their first number
function near(all,v,f){
  const k=all.findIndex(a=>a[0]>=v),b=all[k<0?all.length-1:k],a=all[k<1?(k<0?all.length-1:0):k-1];
  if(a===b||a[0]===b[0])return f(b);
  const t=(v-a[0])/(b[0]-a[0]),x=f(a),y=f(b);return x.map((n,i)=>n+(y[i]-n)*t);
}
const GAMMA=1/2.2; // the measurements are for light, the photo is already stored with this curve
function measured(l,i){
  const focal=parseFloat(i.FocalLength)||P.focal,f=+i.FNumber||8,crop=camera(i)?.[3]||parseFloat(i.FocalLengthIn35mmFormat)/focal||l.c;
  const wide=l.c/crop,unit=wide*Math.hypot(1,l.r),one=STEPS.map(()=>1);
  const green=P.bend&&l.bend.length?near(l.bend,focal,([,...k])=>STEPS.map(r=>{const q=Math.min(r,1.1)*unit;
    return k.length===3?((k[0]*q+k[1])*q+k[2])*q+1-k[0]-k[1]-k[2]:k.length===2?1+(k[0]+k[1]*q*q)*q*q:1-k[0]+k[0]*q*q})):one;
  const edge=n=>P.edge&&l.edge.length?near(l.edge,focal,e=>STEPS.map((r,i)=>{const q=Math.min(r,1.1)*unit*green[i];return (e[n]*q+e[n+1])*q+e[n+2]})):one;
  const fs=[...new Set(l.dark.map(d=>d[0]))].map(z=>[z,l.dark.filter(d=>d[0]===z).map(d=>d.slice(1))]);
  const light=P.dark&&fs.length?near(fs,focal,([,a])=>near(a,f,([,a,b,c])=>STEPS.map(r=>{const q=(Math.min(r,1.05)*wide)**2;return Math.max(.2,1+((c*q+b)*q+a)*q)**-GAMMA}))):one;
  const red=edge(1),blue=edge(4);
  return {red:green.map((g,i)=>g*red[i]),green,blue:green.map((g,i)=>g*blue[i]),light};
}
// lists in a RAW start with their count, the values belong to the middles of equal steps
function stored(i){
  const [d,e,c]=['Distortion','ChromaticAberration','Vignetting'].map(t=>{const [n,...v]=String(i[t+'CorrParams']||'').split(' ').map(Number);return v.slice(0,n||0)});
  if(d.length<2)return null;
  const at=(v,r)=>{const p=Math.max(0,Math.min(v.length-1,r*(v.length-1)-.5)),k=Math.min(v.length-2,Math.floor(p));return v[k]+(v[k+1]-v[k])*(p-k)};
  const green=STEPS.map(r=>P.bend?1+at(d,r)/16384:1),edge=k=>STEPS.map((r,i)=>green[i]*(P.edge&&e.length===2*d.length?1+at(e.slice(k*d.length,(k+1)*d.length),r)/2097152:1));
  return {red:edge(0),green,blue:edge(1),light:STEPS.map(r=>P.dark&&c.length>1?2**((2**(at(c,r)/8192-1)-.5)*GAMMA):1)};
}
// what is used for a photo: { from, name, data }
function lens(x){
  const i=x.info;if(P.lens==='off'||!i||!(P.bend||P.dark||P.edge))return {from:'off'};
  if(P.lens==='pick'){const l=DB.lenses.find(l=>l.n[0]===P.pick);return l?{from:'db',name:l.n.at(-1),data:measured(l,i)}:{from:'none'}}
  if(!RAW.test(x.name))return {from:'jpeg'};
  const own=stored(i);if(own)return {from:'camera',data:own};
  const l=x.lens===undefined?x.lens=match(i):x.lens;return l?{from:'db',name:l.n.at(-1),data:measured(l,i)}:{from:'none'};
}
function found(t){
  const w=t.toLowerCase().split(/\s+/).filter(Boolean);
  const l=DB.lenses.filter(l=>w.every(k=>(l.v+' '+l.n.join(' ')+' '+l.m.join(' ')).toLowerCase().includes(k))).slice(0,12);
  return l.map(l=>`<button class="row" data-phlens="${esc(l.n[0])}" aria-current="${P.pick===l.n[0]}"><b translate="no">${esc(l.n.at(-1))}</b><span translate="no">${esc([l.v,l.m.slice(0,3).join(', ')].filter(Boolean).join(', '))}</span></button>`).join('')||'<p class="hint">Nic takového v databázi není</p>';
}

/* ---------- settings -> arguments ---------- */
function turn(x){
  const a=['-auto-orient',...x.rot?['-rotate',''+x.rot]:[],'-colorspace','sRGB','+repage'];if(!x.tilt)return a;
  const [w,h]=upright(x),[W,H]=turned(x); // straight into the kept part, middle to middle; the options are put back, a resize later would use the filter too. Sharp edges overshoot white and black, which would turn into coloured dots when the light changes
  return [...a,'-virtual-pixel','Edge','-filter','LanczosSharp','-define',`distort:viewport=${W}x${H}+0+0`,'-distort','SRT',`${w/2},${h/2} 1 ${x.tilt} ${W/2},${H/2}`,'-clamp','+repage','+define','distort:viewport','+filter','+virtual-pixel'];
}
const noise=()=>P.noise==='off'||!HAVE_AI?[]:[{model:'scunet.onnx',tile:384,turns:P.noise==='best'?4:1,strength:P.st/100}];
function looks(){
  const a=[],s=P.amount/100;
  if(P.sharp==='unsharp'&&s)a.push('-unsharp',`0x${P.rad/10}+${2*s}+0`);
  if(P.sharp==='lap'&&s)a.push('-morphology','Convolve',`3x3: 0,${-s},0 ${-s},${1+4*s},${-s} 0,${-s},0`);
  if(P.light||P.col)a.push('-modulate',`${100+P.light},${100+2*P.col}`);
  return a;
}
// author or copyright: own is in the photo, put gets written, end is what the new photo will have
function who(x,k){
  const i=x.info||{},tags=WHO[k],at=t=>[i[t.endsWith('*')?Object.keys(i).find(n=>n.startsWith(t.slice(0,-1))):t]??''].flat().join('; ').trim(),own=tags.map(at).find(Boolean)||'';
  const mine=P.rights==='over'||P.rights==='fill'&&!own?P[k]:'';
  // most formats have no IPTC and no texts from a PNG, a value found only there would get lost; several authors or languages can only come from XMP and are copied
  const png=/\.png$/i.test(x.name),put=mine||(P.meta&&(at(tags[1])?png&&`${i[tags[1]]}`===own&&!at('Rights-*'):png||!at(tags[0]))?own:'');
  return {own,put,end:put||(P.meta?own:'')};
}
function camdata(x){
  const put=Object.keys(WHO).map(k=>[WHO[k],who(x,k).put]).filter(a=>a[1]);if(!P.meta&&!put.length)return [];
  // old values are left out of the copy, a new one would only be added to a list of authors
  return ['-q','-q','-m','-overwrite_original',...P.meta?['-tagsFromFile','{in}','-all:all','-IPTC:CodedCharacterSet','--ICC_Profile:all','--MakerNotes','--IFD1:all','--PreviewImage','--JpgFromRaw','--Orientation',...put.flatMap(([t])=>t.map(t=>'--'+t)),...P.nogps?PLACE:[],'-Orientation#=1']:[],
    ...put.length?['-IPTC:CodedCharacterSet=UTF8']:[],...put.flatMap(([t,v])=>INTO.map((g,n)=>`-${g}:${t[n]}#=${v}`))]; // # because a line break would turn into a zero byte
}
function order(x,out){
  const d=dims(x),dev=turn(x),ai=noise(),fin=[],f=P.fmt;
  if(P.crop!=='none')dev.push('-crop',`${d.w}x${d.h}+${d.x}+${d.y}`,'+repage');
  if(d.k>1&&P.how==='ai'&&HAVE_AI)ai.push({model:'esrgan.onnx',tile:256,grow:4,shrink:d.k>2&&d.w*d.h<=12e6?1:2}); // four times everything would need gigabytes
  if(d.k!==1)fin.push(...d.k>1&&P.how!=='ai'?['-filter',{lanczos:'Lanczos',soft:'Mitchell',point:'Point'}[P.how]]:[],'-resize',`${d.W}x${d.H}!`);
  fin.push(...looks());
  if(P.prof==='srgb'||f==='dng')fin.push('-profile','{srgb}');
  fin.push('+profile',f==='dng'?'*':'!icc,*');
  if(!P.meta)fin.push('+set','comment','+set','label'); // ImageMagick would keep the description
  if(['jpg','heic','dng'].includes(f))fin.push('-background','white','-alpha','remove','-alpha','off');
  if(f==='tif')fin.push('-depth','16','-compress','Zip');else if(f==='dng')fin.push('-colorspace','RGB','-type','TrueColor','-depth','16','-compress','None');else fin.push('-depth','8');
  if(f==='png')fin.push('-define','png:exclude-chunks=date,time,tEXt,zTXt,iTXt,eXIf','-define','png:compression-level=4','-define','png:compression-filter=5'); // as small as the default and four times faster
  const save=f==='avif'?['-define','heic:speed=7']:[],cap=capped();
  if(!lossless()&&!cap)fin.push(...save,'-quality',''+P.q);
  // HEVC keeps colours at half the size, so both sides have to be even
  if(f==='heic')fin.push('-gravity','NorthWest','-crop',`${d.W-d.W%2}x${d.H-d.H%2}+0+0`,'+repage');
  const q=Array.from({length:HIGH-LOW+1},(_,i)=>LOW+i);
  return {path:x.path,out,lens:lens(x).data,dev,ai,fin,...cap?{most:Math.round(P.mb*1e6),save:[...save,'-quality','{q}'],levels:[...new Set(f==='heic'?q.map(crf):q)].map(String)}:{},
    heic:['-v','error','-y','-i','one.ppm','-frames:v','1','-vf','scale=out_color_matrix=bt601:out_range=full:flags=accurate_rnd+full_chroma_int,format=yuv420p','-c:v','libx265','-preset','medium','-crf',cap?'{q}':''+crf(P.q),
      '-x265-params','log-level=error:keyint=1:repeat-headers=1:range=full:colorprim=bt709:transfer=iec61966-2-1:colormatrix=smpte170m','-f','hevc','out.hevc'],
    meta:camdata(x),dng:f==='dng'?['-q','-q','-m','-overwrite_original',...DNG]:[]};
}
const outDir=x=>P.dir+(P.sub?`${en()?'Edited':'Upraveno'} (${NAME||'fotky'})\\${x.sub.replace(/\//g,'\\')}`:'');
// a RAW and a JPEG of the same name in one folder would meet, so the first one's kind is added to the name
function outName(x,list){
  const stem=n=>n.replace(/\.[^.]*$/,''),twin=list.some(y=>y!==x&&(P.sub?y.sub===x.sub:true)&&stem(y.name).toLowerCase()===stem(x.name).toLowerCase()),d=x.w&&P.sized&&dims(x);
  return stem(x.name)+(twin?' '+x.name.split('.').pop().toUpperCase():'')+(P.named?`_${FMT[P.fmt][0].replace(/ 16.*/,'').replace(' ','')}${lossless()?'':capped()?`-${P.mb}MB`:'-'+P.q}`:'')+(d?`_${d.W}x${d.H}`:'')+'.'+P.fmt;
}

/* ---------- estimate ---------- */
// first guesses from a 24 Mpx photo on an RTX 4060 Laptop, finished photos correct them
const SPEED1={jpg:1.2,heic:6,avif:6,webp:4,jxl:4,png:7,tif:8,dng:5};
const aiKey=()=>(P.noise==='off'?'':P.noise)+(P.size==='up'&&P.how==='ai'?'up':'')+(capped()?' mb':'');
const weight=(x,q)=>{const [w,h]=x.w?turned(x):[6000,4000],d=x.w?dims(x):{W:w,H:h};return d.W*d.H/1e3*FMT[P.fmt][2]*(lossless()?1:Math.pow(2,(q-88)/11))};
function guess(x){
  const [w,h]=x.w?turned(x):[6000,4000],d=x.w?dims(x):{w,h,W:w,H:h,k:1},m=d.w*d.h/1e6,M=d.W*d.H/1e6;
  const secs=.5+(RAW.test(x.name)?2:.6)*w*h/24e6+(P.noise==='off'?0:2+m*(P.noise==='best'?3.6:.9))+(d.k>1&&P.how==='ai'?2+m*10:0)+SPEED1[P.fmt]*M/24*(capped()?3:1); // the search takes about four tries
  const kb=capped()?Math.min(weight(x,HIGH),P.mb*1e3/learned('photo size '+P.fmt)):weight(x,P.q);
  return {secs,kb};
}
function est(list=picked()){
  let secs=0;const t=list.map(guess).reduce((a,b,i)=>{secs+=b.secs*learned('photo '+P.fmt+its(list[i],aiKey));return {secs:a.secs+b.secs,kb:a.kb+b.kb}},{secs:0,kb:0});
  return {secs,kb:t.kb*learned('photo size '+P.fmt),frames:list.length,raw:t};
}
[lens,order,guess]=[lens,order,guess].map(f=>(x,...a)=>its(x,()=>f(x,...a))); // these always follow the photo's own filters

/* ---------- conversion ---------- */
function job(){
  // copies, so a crop or rotation changed later does not reach the queue
  const list=picked().map(x=>({...x,box:x.box&&{...x.box},own:x.own&&{...x.own},asked:x.info?x.asked:undefined})),keep={...P},e=est(list),own=list.filter(x=>x.own).length;
  return {name:fotek(list.length)+(NAME?`, ${NAME}`:''),s:{},args:[],status:'wait',p:0,est:e,out:'',
    summary:`${FMT[P.fmt][0]}${lossless()?'':', '+grade()}${list.every(x=>its(x,()=>P.noise==='off'))?'':', '+tr('odšumění')}${own?`, ${own} ${tr('s vlastními filtry')}`:''}`,
    photo:{list:[...list],left:[...list],set:keep,root:NAME,bytes:0,bad:[],over:[],lost:[]}};
}
// the arguments are put together with the settings from the moment the job was added
function as(set,name,f){const p=P,n=NAME;P=set;NAME=name;try{return f()}finally{P=p;NAME=n}}
async function convert(en,job){
  const j=job.photo,all=j.list.length,alive=()=>S.runs.includes(en),wait=async()=>{while(alive()&&en.paused)await new Promise(r=>setTimeout(r,200))};
  const began=Date.now(),first=all-j.left.length;
  while(j.left.length){
    const x=j.left[0],n=all-j.left.length;en.note=`Fotka ${n+1} z ${all}`;en.at=n;en.of=all;en.name=x.name;part(en,{Progress:0});
    try{
      await info(x);await wait();if(!alive())return;
      if(x.bad)throw Error(x.bad);
      const r=await api('photo',{run:en.id,...as(j.set,j.root,()=>order(x,outDir(x)+outName(x,j.list)))});
      if(!alive()||r.stopped)return;
      j.bytes+=r.size;job.out=r.out;if(r.over)j.over.push(`${x.name} (${mbs(Math.ceil(r.size/1e4)/100)})`);
      if(!r.whole&&j.set.rights!=='leave'&&(j.set.author||j.set.copy))j.lost.push(x.name);
    }catch(e){if(!alive())return;j.bad.push(x.name);log(`Fotka se nepovedla: ${x.name} | ${e.message}`);j.why=e.message}
    j.left.shift();
    const done=n+1-first;en.left=((Date.now()-began-en.idle)/1e3)/done*j.left.length;
  }
  part(en,{Progress:0});
  if(j.bad.length===all)throw Error(j.why);
  const bad=[];if(j.over.length)bad.push(`Do ${mbs(j.set.mb)} se nevešlo: ${j.over.join(', ')}. Uložilo se to v nejnižší kvalitě, zkus fotku zmenšit v záložce Velikost.`);
  if(j.lost.length)bad.push(`Autora a copyright se nepovedlo zapsat: ${j.lost.join(', ')}.`);
  if(j.bad.length)bad.push(`Nepovedlo se: ${j.bad.join(', ')} (${j.why})`);
  if(bad.length)job.err=bad.join(' ');
  if(!j.bad.length&&!first&&!en.idle)as(j.set,j.root,()=>{const k=[...new Set(j.list.map(x=>its(x,aiKey)))];if(k[1]!==undefined)return; // a mix of slow and fast photos teaches nothing
    teach('photo '+P.fmt+k[0],(Date.now()-began)/1e3,job.est.raw.secs);if(!capped())teach('photo size '+P.fmt,j.bytes/1e3,job.est.raw.kb)});
  return {out:job.out,size:j.bytes};
}
function part(en,w){en.p=en.job.p=(en.at+w.Progress)/en.of*100;if(en===S.enc)renderStatus();moveBar(en)}

/* ---------- views ---------- */
const tile=(k,v,[l,n,t,a],dis)=>`<button class="tile" data-ph="${k}" data-val="${v}" aria-pressed="${P[k]===v}" ${dis?'disabled':''}><b>${l}${t?I(t,false):''}</b>${n?`<span>${n}</span>`:''}${a?load(a):''}</button>`;
const segm=(k,o)=>`<div class="seg" role="group">${o.map(([v,l])=>`<button data-ph="${k}" data-val="${v}" aria-pressed="${String(P[k])===String(v)}">${l}</button>`).join('')}</div>`;
const chip=(k,v,l)=>`<button class="chip" data-ph="${k}" data-val="${v}" aria-pressed="${String(P[k])===String(v)}">${l}</button>`;
const row=(k,v,l,t)=>`<button class="row" data-phsel="${k}" data-val="${v}" aria-current="${U.sel[k]===v}"><b>${l}</b><span>${t}</span></button>`;
const tick=(k,l,t,dis)=>`<label class="check ${dis?'dis':''}"><input type="checkbox" data-phchk="${k}" ${P[k]&&!dis?'checked':''} ${dis?'disabled':''}><div><b>${l}${t?I(t):''}</b></div></label>`;
const range=(k,l,min,max,u,ends,t)=>slider({id:'ph-'+k,min,max,val:P[k],label:l,tip:t||' ',value:(min<0&&P[k]>0?'+':'')+P[k]+u,ends}).replace(/<span class="info-i" data-tip=" ".*?<\/span>/,'');
const px=(w,h)=>`${cz(w)} × ${cz(h)}`;
const pane=(l,r)=>`<div class="split">${l}${r}</div>`;
const left=(t,n,rows)=>`<section class="panel"><div class="panel-h">${t}${n?`<span>${n}</span>`:''}</div><div class="list">${rows}</div></section>`;

function basic(){
  const x=now(),i=x.info,f=v=>v===undefined||v===''?'':v;
  const facts=!i?[]:[['Formát',x.name.split('.').pop().toUpperCase()],['Rozlišení',`${px(x.w,x.h)} (${cz(x.w*x.h/1e6,1)} Mpx)`],['Velikost',mb(x.size)],['Foťák',f(i.Model)],['Objektiv',f(i.LensModel)],['Vyfoceno',f(i.DateTimeOriginal).replace(/\b0(?=\d\. )/g,'')],
    ['ISO',i.ISO&&cz(+i.ISO)],['Čas',i.ExposureTime&&i.ExposureTime+' s'],['Clona',i.FNumber&&'f/'+i.FNumber],['Ohnisko',f(i.FocalLength)],['Barvy',f(i.ProfileDescription||i.ColorSpace)],['Poloha',i.GPSPosition&&'uložená ve fotce'],['Autor',who(x,'author').own,1],['Copyright',who(x,'copy').own,1]].filter(a=>a[1]);
  let sub='';
  const rows=LIST.map(p=>{const h=p.sub!==sub?`<div class="phsub" translate="no">${esc(p.sub.replace(/[\\/]$/,''))}</div>`:'';sub=p.sub;
    return `${h}<div class="phrow" data-phcur="${p.i}" aria-current="${p.i===cur}"><input type="checkbox" data-phon="${p.i}" ${p.on?'checked':''} aria-label="Převést ${esc(p.name)}"><img alt="" data-th="${p.i}" ${p.t160?`src="${p.t160}"`:''}><button data-phcur="${p.i}" translate="no"><b>${esc(p.name)}</b><span>${mb(p.size)}${p.own?`, <em>${tr('vlastní filtry')}</em>`:''}</span></button></div>`}).join('');
  return `<div class="split phbase"><section class="panel"><div class="panel-h">Fotky<label class="phall"><input type="checkbox" data-phall ${picked().length===LIST.length?'checked':''}>${picked().length} z ${LIST.length}</label></div><div class="list phlist">${rows}</div></section>
  <div class="phcol"><section class="panel phbig">${x.bad?`<p class="empty">${esc(x.bad)}</p>`:`<div class="phfit" style="${frame(x)}"><img id="phimg" alt="${esc(x.name)}" ${x.t1800?`src="${x.t1800}"`:''} style="${lay(x)}"></div>`}</section><section class="panel phfacts">${facts.map(([a,b,raw])=>`<div><span>${a}</span><b${raw?' translate="no"':''}>${esc(b)}</b></div>`).join('')||(x.bad?'':'<div><span>Načítám…</span><b>&nbsp;</b></div>')}</section></div></div>`;
}
// turning shown right away, before anything is computed: a frame with the shape of the result and the whole photo turned behind it
const frame=x=>{const [w,h]=turned(x);return w?`aspect-ratio:${w}/${h};width:min(100cqw,${w/h*100}cqh);height:auto`:''};
const lay=x=>{const [w,h]=turned(x);return w?`width:${x.w/w*100}%;height:${x.h/h*100}%;left:${(1-x.w/w)*50}%;top:${(1-x.h/h)*50}%;object-fit:fill;transform:rotate(${x.rot+x.tilt}deg)`:''};
const deg=t=>(t>0?'+':'')+cz(t,1)+'°';
const stays=x=>{const [w,h]=upright(x),[W,H]=turned(x);return x.tilt&&w?`Zůstane ${px(W,H)} px, ${Math.floor(W*H/w/h*100)} % fotky`:'Fotka zůstane celá'};
const ratios=()=>`<div class="chips">${chip('crop','none','Bez ořezu')}${RATIO.map(r=>chip('crop',r,r)).join('')}${chip('crop','free','Volně')}</div>`;
function cropper(){
  const x=now(),[w,h]=turned(x);if(!w)return '';
  return `<div class="phcrop" id="phcrop" style="aspect-ratio:${w}/${h};max-width:min(100%,calc((100vh - 400px)*${w/h}))"><img id="phimg" alt="" ${x.t1800?`src="${x.t1800}"`:''} style="${lay(x)}">${P.crop==='none'?'':`<div class="phbox" id="phbox" tabindex="0" aria-label="Výřez, posune se šipkami">${['nw','ne','sw','se'].map(k=>`<i data-h="${k}"></i>`).join('')}</div>`}</div>
  ${P.crop==='none'?'':'<div class="phbar"><button class="tb" data-phmid>Na střed</button><span class="hint" id="phkeep"></span></div><p class="hint">Rámeček posuneš myší, rohem ho zmenšíš. Každá fotka si pamatuje svoje místo.</p>'}`;
}
function sizes(){
  const s=U.sel.size,x=now(),d=x.w?dims():{ow:1,oh:1,w:1,h:1,W:1,H:1,k:1},z=120/Math.max(d.w,d.h,d.W,d.H),dn=P.size==='down',e=dn?'down':'up';
  const what=P.size==='keep'?'Jako originál':tr(dn?'Zmenšit na':'Zvětšit na')+' '+(P.by==='pct'?(dn?P.pdown:P.pup)+' %':cz(P[e])+' px');
  return pane(left('Velikost','',row('size','scale','Změna velikosti',what)+row('size','crop','Ořez',{none:'Bez ořezu',free:'Volně'}[P.crop]||P.crop)+row('size','rot','Otočení',[x.rot&&x.rot+'°',x.tilt&&deg(x.tilt)].filter(Boolean).join(', ')||'Podle foťáku')),
  `<section class="panel detail">${s==='scale'?`<h2>Změna velikosti</h2><div class="block">${segm('size',[['keep','Jako originál'],['down','Zmenšit'],['up','Zvětšit']])}</div>
  ${P.size==='keep'?'':`<div class="block"><span class="lbl">Podle čeho</span>${segm('by',[['res','Rozlišení'],['pct','Procenta'],['asp','Poměr stran']])}</div>
    ${P.by==='pct'?`<div class="block">${dn?range('pdown','Z původní velikosti',5,100,' %',['5 %','100 %']):range('pup','Z původní velikosti',100,400,' %',['100 %','400 %'])}</div>`:''}
    ${P.by==='asp'?`<div class="block"><span class="lbl">Poměr stran${I('Co se do poměru nevejde, se ořízne. Kde, určíš rámečkem níž. Fotka se nikdy nezdeformuje.')}</span>${ratios()}</div>`:''}
    ${P.by==='pct'?'':`<div class="block"><span class="lbl">Delší strana${I(dn?'Kratší strana se dopočítá, fotka se nezdeformuje. Menší fotky zůstanou, jak jsou.':'Kratší strana se dopočítá, fotka se nezdeformuje. Větší fotky zůstanou, jak jsou.')}</span><div class="chips">${(dn?[[1080,'Instagram'],[1920,'Full HD'],[2560,'QHD'],[3840,'4K']]:[[7680,'8K'],[9000,''],[12000,'']]).map(([v,l])=>chip(e,v,(l?l+', ':'')+cz(v)+' px')).join('')}<span class="field"><input class="input num" type="number" min="16" max="24000" data-phnum="${e}" value="${P[e]}" aria-label="Vlastní delší strana"> px</span></div></div>`}
    ${dn?'':`<div class="block"><span class="lbl">Jak zvětšit</span><div class="tiles">${Object.keys(HOWUP).map(k=>tile('how',k,HOWUP[k],k==='ai'&&!HAVE_AI)).join('')}</div></div>`}`}
  ${P.size!=='keep'&&P.by==='asp'?cropper():''}
  <div class="diagram"><div class="dbox" style="width:${d.w*z}px;height:${d.h*z}px"></div><div class="dnum"><b>${px(d.w,d.h)}</b><span>${P.crop==='none'?x.tilt?'po srovnání':'originál':'po ořezu'}</span></div><div class="arrow">→</div><div class="dbox out" style="width:${d.W*z}px;height:${d.H*z}px"></div><div class="dnum"><b id="phout">${px(d.W,d.H)}</b><span>výsledek</span></div></div>`
  :s==='crop'?`<h2>Ořez</h2><div class="block">${ratios()}</div>${cropper()}`
  :`<h2>Otočení</h2><div class="block"><div class="seg" role="group">${[0,90,180,270].map(r=>`<button data-phrot="${r}" data-val="${r}" aria-pressed="${x.rot===r}">${r?r+'°':'Podle foťáku'}</button>`).join('')}</div><p class="hint">Platí jen pro tuhle fotku.</p></div>
  <div class="phlev"><div class="phctl">${slider({id:'phtilt',min:-15,max:15,step:.1,val:x.tilt,label:'Srovnat horizont',value:'',ends:['Doleva','Doprava'],tip:'Fotka se pootočí o pár stupňů. Prázdné rohy, které tím vzniknou, se odříznou a poměr stran zůstane stejný.'})}<label class="field"><input class="input num" type="number" id="phdeg" min="-15" max="15" step="0.1" value="${x.tilt}" aria-label="Úhel ve stupních"> °</label><button class="tb" data-phflat ${x.tilt?'':'disabled'}>Vynulovat</button></div>
  <p class="hint">Nebo na fotce natáhni čáru podél horizontu, třeba i podél hrany domu. Fotka se podle ní srovná.</p><p class="hint" id="phleft">${stays(x)}</p></div>
  <div class="phbig in"><div class="phfit" id="phlevel" style="${frame(x)}"><img id="phimg" alt="" ${x.t1800?`src="${x.t1800}"`:''} style="${lay(x)}"><i></i><svg><line/><line/></svg></div></div>`}</section>`);
}
// which photo is shown and whether its filters are its own
function whose(){
  const x=now(),n=LIST.filter(y=>y.own).length,to=picked().filter(y=>y!==x).length;if(LIST.length<2)return '';
  const go=(d,l,p)=>`<button class="tb ico" data-phgo="${d}" title="${l}" aria-label="${l}" ${LIST[cur+d]?'':'disabled'}><svg viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width="1.6" aria-hidden="true"><path d="${p}"/></svg></button>`;
  return `<div class="phwho"><div class="phwalk">${go(-1,'Předchozí fotka','M10 3 5 8l5 5')}<div><b translate="no" title="${esc(x.name)}">${esc(x.name)}</b><span>${cur+1} z ${LIST.length}</span></div>${go(1,'Další fotka','m6 3 5 5-5 5')}</div>
  <div class="field"><div class="seg" role="group">${[['','Všechny fotky'],[1,'Jen tahle']].map(([v,l])=>`<button data-phown data-val="${v}" aria-pressed="${!!x.own===!!v}">${l}</button>`).join('')}</div>${I('Jen tahle: filtry nastavíš zvlášť pro tuhle fotku a ostatní se nezmění. Přepnutím zpátky se její vlastní filtry zahodí.')}</div>
  ${x.own?`<div class="field"><button class="tb" data-phcopy ${to?'':'disabled'}>Zkopírovat na vybrané (${to})</button>${I('Vybrané jsou fotky zaškrtnuté v záložce Základ. Pokud už mají vlastní filtry, přepíšou se.')}</div>`
  :n?`<div class="field"><span class="hint">Vlastní filtry: ${fotek(n)}</span><button class="tb" data-phdrop>Zrušit všem</button></div>`:''}</div>`;
}
const signed=n=>n?(n>0?'+':'')+n:'Vypnuto';
function filters(){
  const s=U.sel.filt,x=now(),c=shot?.x===x?shot:null,n=(P.lens!=='off')+(P.noise!=='off')+(P.sharp!=='off')+!!P.light+!!P.col;
  const used=s==='lens'&&x.info?lens(x):null;
  const ctl={lens:'',noise:P.noise==='off'?'':range('st','Síla',0,100,' %',['Nechat zrno','Úplně vyhladit'],'Pod 100 % se vrátí kousek původního zrna, aby fotka nevypadala jako z plastu.'),
    sharp:P.sharp==='off'?'':range('amount','Síla',0,100,' %',['Šetrněji','Výrazněji'])+(P.sharp==='unsharp'?range('rad','Šířka hran',5,40,'',['Jemné detaily','Velké hrany'],'Jak široký okraj kolem hran se zvýrazní. Na web stačí málo, na tisk víc.'):''),
    light:range('light','Síla',-50,50,'',['Tmavší','Světlejší']),col:range('col','Síla',-50,50,'',['Šedší','Barevnější'])}[s];
  return pane(left('Filtry',n+' zapnuto',whose()+row('filt','lens','Objektiv',LENS[P.lens][0])+row('filt','noise','Odšumění',P.noise==='off'?'Vypnuto':tr(NOISE[P.noise][0])+', '+P.st+' %')+row('filt','sharp','Doostření',P.sharp==='off'?'Vypnuto':SHARP[P.sharp][0]+', '+P.amount+' %')+row('filt','light','Světlo',signed(P.light))+row('filt','col','Sytost barev',signed(P.col))),
  `<section class="panel detail"><h2>${{lens:'Objektiv',noise:'Odšumění',sharp:'Doostření',light:'Světlo',col:'Sytost barev'}[s]}</h2>
  ${s==='lens'?`<div class="block"><div class="tiles">${Object.keys(LENS).map(k=>tile('lens',k,LENS[k])).join('')}</div></div>
  ${P.lens==='pick'?`<div class="block"><input class="input" id="phfind" style="width:100%;max-width:560px" placeholder="Hledat objektiv, třeba sony 16-50" aria-label="Hledat objektiv" value="${esc(U.find??P.pick)}"><div class="list phfound" id="phfound">${found(U.find??P.pick)}</div>${x.info&&!parseFloat(x.info.FocalLength)?`<label class="field" style="margin-top:10px">Ohnisko <input class="input num" type="number" min="4" max="1000" data-phnum="focal" value="${P.focal}"> mm</label>`:''}</div>`:''}
  ${P.lens==='off'?'':`<div class="phticks">${tick('bend','Narovnat prohnutí','Širokoúhlé objektivy ohýbají rovné čáry do oblouku.')}${tick('dark','Zesvětlit rohy','Skoro každý objektiv má rohy fotky tmavší než střed.')}${tick('edge','Odstranit barevné okraje','Fialové a zelené linky na hranách, hlavně u krajů fotky.')}</div>`}
  ${used&&used.from!=='off'?`<p class="hint">${{camera:'Použijí se údaje, které do fotky uložil foťák.',db:`Z databáze: ${esc(used.name||'')}`,jpeg:'Tuhle fotku už narovnal foťák sám.',none:P.lens==='pick'?'Vyber objektiv ze seznamu.':'Tenhle objektiv v databázi není. Zkus ho vybrat ručně.'}[used.from]}</p>`:''}`
  :s==='noise'?`<div class="block"><div class="tiles">${Object.keys(NOISE).map(k=>tile('noise',k,NOISE[k],k!=='off'&&!HAVE_AI)).join('')}</div></div>`:s==='sharp'?`<div class="block"><div class="tiles">${Object.keys(SHARP).map(k=>tile('sharp',k,SHARP[k])).join('')}</div></div>`:''}
  <div class="phctl">${ctl}${s==='lens'?'':segm('zoom',[['full','Detail'],['fit','Celá fotka']])}${P.zoom==='full'&&s!=='lens'?`<div class="phmap" id="phmap" title="Kliknutím vybereš místo">${x.t160?`<img src="${x.t160}" alt="" style="${lay(x)}">`:''}<i id="phspot"></i></div>`:''}</div>
  <div class="compare phcmp ${c?'':'busy'}" style="--c:${S.cmp}%"><img id="phbefore" alt="Před" ${c?`src="${c.before}"`:''}><div class="after"><img id="phafter" alt="Po" ${c?`src="${c.after}"`:''}></div><span class="busy-t" id="phbusy">${x.bad?esc(x.bad):'Připravuji náhled…'}</span><input type="range" id="cmp" min="0" max="100" value="${S.cmp}" aria-label="Porovnání před a po"><div class="line"></div><span class="lab" style="left:10px">Před</span><span class="lab" style="right:10px">Po</span><span class="lab phwait" id="phwait" hidden>Počítám…</span></div></section>`);
}
const metaText=()=>P.meta?P.nogps?'Přenést bez polohy':'Přenést':P.rights!=='leave'&&(P.author||P.copy)?'Jen autor a copyright':'Smazat';
const text=(k,l,hint)=>`<label class="phtext"><span>${l}</span><textarea class="input" id="phtext-${k}" data-phtext="${k}" rows="1" maxlength="2000" spellcheck="false" translate="no" placeholder="${esc(tr(hint))}">\n${esc(P[k])}</textarea></label>`;
function ends(x){
  if(!x.info)return x.bad?'':'<p class="hint">Načítám…</p>';
  const a=[['Autor','author'],['Copyright','copy']].map(([l,k])=>[l,who(x,k),P[k]]);
  return `<div class="phfacts in">${a.map(([l,w])=>`<div><span>${l}</span><b${w.end?' translate="no"':''}>${esc(w.end||'Nic')}</b></div>`).join('')}</div>${!P.meta&&P.rights==='fill'&&a.some(([,w,p])=>w.own&&p)?'<p class="hint">Fotka už autora nebo copyright má, ale přenos údajů je vypnutý. Zapni ho, nebo vyber Přepsat.</p>':''}`;
}
function format(){
  const s=U.sel.fmt,x=now(),list=picked(),l=lossless(),g=guess(x),k=learned('photo size '+P.fmt),big=x.w&&dims();
  const T=f=>tile('fmt',f,[FMT[f][0],FMT[f][1],FMT[f][3]],f==='heic'&&!HAVE_FF);
  return pane(left('Výstup','',row('fmt','fmt','Formát',FMT[P.fmt][0]+', '+grade())+row('fmt','meta','Údaje a barvy',metaText())+row('fmt','save','Kam uložit',`<span translate="no">${esc(P.dir.replace(/\\$/,'').split('\\').pop()||P.dir)}</span>`)),
  `<section class="panel detail">${s==='fmt'?`<h2>Formát</h2><div class="group"><div class="group-h"><b>Na sdílení a uložení</b></div><div class="tiles">${['jpg','heic','avif','webp','jxl'].map(T).join('')}</div></div>
  <div class="group"><div class="group-h"><b>Bez ztráty, na další úpravy</b></div><div class="tiles">${['png','tif','dng'].map(T).join('')}</div></div>
  ${l?'':`<div class="block">${segm('aim',[['q','Kvalita'],['mb','Velikost souboru']])}</div><div class="block">${P.aim==='q'?range('q','Kvalita',40,100,'',['Menší soubor','Lepší obraz']):`<span class="lbl">Každá fotka nejvýš${I('Kvalita se u každé fotky dopočítá sama, aby byla co nejlepší a soubor se přitom vešel. Když je fotka malá, vyjde soubor menší. Převod trvá o něco déle.')}</span><div class="chips">${[1,2,5,10].map(v=>chip('mb',v,v+' MB')).join('')}<span class="field"><input class="input num" type="number" min="0.1" max="500" step="0.1" data-phnum="mb" value="${P.mb}" aria-label="Vlastní velikost v MB"> MB</span></div>`}</div>`}
  ${capped()&&x.w&&weight(x,LOW)*k>P.mb*1e3?`<div class="warn">Do ${mbs(P.mb)} se tahle fotka nejspíš nevejde ani v nejnižší kvalitě. Zmenši ji v záložce Velikost, nebo dej víc MB.</div>`:''}
  ${big&&P.fmt==='heic'&&big.W*big.H>35651584?'<div class="warn">HEIC pojme nejvýš 35 Mpx. Zmenši fotku nebo vyber jiný formát.</div>':''}${big&&P.fmt==='webp'&&Math.max(big.W,big.H)>16383?'<div class="warn">WebP pojme nejvýš 16 383 px na delší straně. Zmenši fotku nebo vyber jiný formát.</div>':''}
  <div class="diagram"><div class="dnum"><b>${mb(x.size)}</b><span translate="no">${esc(x.name)}</span></div><div class="arrow">→</div><div class="dnum"><b id="phkb">${size(g.kb*k)}</b><span>odhad velikosti</span></div>${list.length>1?`<div class="dnum"><b id="phall">${size(est().kb)}</b><span>všechny vybrané</span></div>`:''}</div>`
  :s==='meta'?`<h2>Údaje a barvy</h2><div class="block">${tick('meta','Přenést údaje z foťáku','Datum, foťák, objektiv, ISO, clona a čas zůstanou uložené i v nové fotce.')}${tick('nogps','Smazat polohu','Odstraní místo, kde fotka vznikla. Hodí se, než ji dáš na internet.',!P.meta)}</div>
  <div class="block"><span class="lbl">Barvy${I('Obyčejné obrazovky a web počítají s sRGB. Když nevíš, vyber ho.')}</span>${segm('prof',[['src','Jako originál'],['srgb','sRGB']])}</div>
  <div class="block"><span class="lbl">Autor a copyright${I('Jméno a práva uložené uvnitř souboru, na fotce vidět nejsou. Přečte je třeba Lightroom nebo fotobanka.')}</span>${segm('rights',[['leave','Nechat z fotky'],['fill','Doplnit, kde chybí'],['over','Přepsat']])}
  ${P.rights==='leave'?'':`${text('author','Autor','Jméno')}${text('copy','Copyright','© Jméno')}<p class="hint">Prázdné pole nic nezmění.</p>${who(x,'author').own||who(x,'copy').own?'<div class="phbar"><button class="tb" data-phtake>Převzít z téhle fotky</button></div>':''}`}</div>
  <div class="block"><span class="lbl">Tahle fotka bude mít</span><div id="phends">${ends(x)}</div></div>`
  :`<h2>Kam uložit</h2><div class="block"><label for="phdir">Složka</label><div class="field" style="max-width:560px"><input class="input" id="phdir" style="flex:1" value="${esc(P.dir)}"><button class="tb" data-phdir>Vybrat</button></div></div>
  <div class="block">${tick('sub','Zachovat podsložky','Vytvoří složku Upraveno s názvem původní složky a v ní stejné podsložky. Vypnuté uloží všechny fotky na jednu hromadu.')}${tick('named','Formát v názvu','Přidá na konec názvu formát a kvalitu, třeba DSC04121_JPEG-88.jpg. Hodí se, když zkoušíš víc nastavení.')}${tick('sized','Rozměry v názvu')}</div>
  <div class="block"><span class="lbl">Výsledek</span><p class="hint phpath" translate="no">${esc(outDir(x)+outName(x,list))}</p></div>`}</section>`);
}

/* ---------- drawing ---------- */
const tabs=[['basic','Základ'],['size','Velikost'],['filt','Filtry'],['fmt','Formát']];
const swap=()=>`<div class="seg phmode" role="group"><button data-phmode="0" data-val="0" aria-pressed="${!on}">Video</button><button data-phmode="1" data-val="1" aria-pressed="${on}">Fotky</button></div>`;
function head(){
  const x=now();document.body.classList.toggle('nosrc',!x);
  $('#btnAdd').disabled=!picked().length;$('#btnPre').disabled=!x;
  $('#srcName').textContent=x?x.name:'';$('#srcMeta').textContent=x?[x.w&&px(x.w,x.h),mb(x.size)].filter(Boolean).join(', '):'';
}
function draw(){
  head();const x=now();
  if(!x){$('#view').innerHTML=`<div class="start">${swap()}<b>Přetáhni sem fotky</b>${HAVE_ALL?'':'<div class="warn">V instalaci chybí programy na fotky.</div>'}<div><button class="tb" data-src-action="file">Otevřít soubor</button><button class="tb" data-src-action="folder">Otevřít složku</button></div></div>`;return}
  $('#tabs').innerHTML=tabs.map(([id,l])=>`<button class="tab" role="tab" data-phtab="${id}" aria-selected="${U.tab===id}">${l}</button>`).join('')+swap();
  const top=$('.phlist')?.scrollTop,tall=$('.phfacts')?.offsetHeight;
  $('#view').innerHTML={basic,size:sizes,filt:()=>its(x,filters),fmt:format}[U.tab]();
  if(U.tab==='basic'){$('.phlist').scrollTop=top??0;if(!x.info&&tall)$('.phfacts').style.minHeight=tall+'px';for(const i of document.querySelectorAll('[data-th]'))if(!i.src)seen.observe(i)}
  place();
  if(!x.info&&!x.bad)info(x).then(()=>{if(on&&now()===x)render()});
  const im=$('#phimg');if(im&&!x.t1800)thumb(x,1800).then(u=>{const i=$('#phimg');if(i&&now()===x)i.src=u}).catch(()=>{});
  if(U.tab==='filt'){if(!x.t160)thumb(x,160).then(()=>{if(on&&now()===x)render()}).catch(()=>{});look()}
}
function place(){
  const b=$('#phbox'),x=now();if(!x?.w)return;
  if(b){const c=box();Object.assign(b.style,{left:c.x*100+'%',top:c.y*100+'%',width:c.w*100+'%',height:c.h*100+'%'});
    const d=dims();$('#phkeep').textContent='Zůstane '+px(d.w,d.h)+' px';if($('#phout'))$('#phout').textContent=px(d.W,d.H)}
  const s=$('#phspot');if(s){const a=area(x),[w,h]=turned(x);Object.assign(s.style,{left:a.x/w*100+'%',top:a.y/h*100+'%',width:a.w/w*100+'%',height:a.h/h*100+'%'});$('#phmap').style.aspectRatio=w+'/'+h}
}
// the part of a photo shown pixel for pixel, as large as the preview
function area(x){
  const c=$('.phcmp'),z=devicePixelRatio,[w,h]=turned(x),W=Math.min(w,Math.round((c?.clientWidth||1100)*z)),H=Math.min(h,Math.round((c?.clientHeight||400)*z)),f=x.spot||[.5,.5];
  return {w:W,h:H,x:Math.round(Math.max(0,Math.min(w-W,f[0]*w-W/2))),y:Math.round(Math.max(0,Math.min(h-H,f[1]*h-H/2)))};
}
// the real result of the filters, computed by the same steps as the conversion
async function look(){
  const x=now(),me=++run;await info(x);if(me!==run||x.bad)return;
  place();
  const own=U.sel.filt==='lens',a=P.zoom==='full'&&!own?area(x):null,dev=[...turn(x),...a?['-crop',`${a.w}x${a.h}+${a.x}+${a.y}`,'+repage']:[]];
  const l=lens(x).data,ask=its(x,()=>({path:x.path,lens:l,plain:own,key:JSON.stringify([x.path,dev,own?0:P.noise,own,l]),dev,ai:own?[]:noise(),fin:own?[]:looks()})),id=JSON.stringify(ask);
  if(shot?.id===id)return;
  const say=setTimeout(()=>{const w=$('#phwait');if(w&&me===run)w.hidden=false},250);
  try{const r=await api('photoview',ask);if(me!==run)return;if(!r)return;
    const im=new Image();im.src=r.after;await im.decode().catch(()=>{});if(me!==run)return;
    shot={...r,id,x};const el=$('.phcmp');
    if(el){$('#phbefore').src=r.before;$('#phafter').src=r.after;el.classList.remove('busy')}}
  catch(e){if(me===run&&$('#phbusy')){$('.phcmp').classList.add('busy');$('#phbusy').textContent='Náhled se nepovedl'}}
  finally{clearTimeout(say);if(me===run&&$('#phwait'))$('#phwait').hidden=true}
}

/* ---------- presets ---------- */
// The same shape as PARTS for video. Every key that has no other place belongs to Formát, so new ones are saved on their own;
// what a preset does not know comes from DEF. fix: what this computer lacks and how to say it.
const SIZE=['size','by','down','up','pdown','pup','how','crop'],STAY=['dir','sub','zoom','rights','author','copy']; // who took the photos does not change with a preset
const partOf=k=>SIZE.includes(k)?'size':FILT.includes(k)?'filt':STAY.includes(k)?'':'fmt';
function piece(id,name,fix,more){
  const cut=o=>Object.fromEntries(Object.keys(DEF).filter(k=>partOf(k)===id).map(k=>[k,o[k]??DEF[k]])),mend=o=>fix(cut(o))||[];
  return {name,get:()=>cut(P),fit:o=>({...cut(o),...mend(o)[0]}),set:o=>{Object.assign(P,o);U.find=undefined;save()},say:o=>[mend(o)[1]],...more?.(cut,mend)};
}
const PIECES={size:piece('size','Velikost',o=>!HAVE_AI&&o.size==='up'&&o.how==='ai'&&[{how:'lanczos'},'Chybí AI modely, místo nich se použije Lanczos']),
  filt:piece('filt','Filtry',o=>!HAVE_AI&&o.noise!=='off'&&[{noise:'off'},'Chybí AI modely, odšumění zůstalo vypnuté'],(cut,mend)=>({
    own:()=>now()?.own&&cut(now().own),say(o){const n=LIST.filter(x=>x.own).length;return [mend(o)[1],n&&`Vlastní filtry zůstaly: ${fotek(n)}`]}})),
  fmt:piece('fmt','Formát',o=>!HAVE_FF&&o.fmt==='heic'&&[{fmt:'jpg'},'Chybí FFmpeg, místo HEIC se použije JPEG'])};

/* ---------- events ---------- */
function set(k,v){
  at(k)[k]=typeof DEF[k]==='number'?+v:v;
  if(k==='by'&&v==='asp'&&P.crop==='none')P.crop='4 : 5';
  save();render();
}
document.addEventListener('click',ev=>{
  const t=ev.target.closest('[data-phmode],[data-phtab],[data-phsel],[data-ph],[data-phcur],[data-phrot],[data-phmid],[data-phdir],[data-phlens],[data-phgo],[data-phown],[data-phcopy],[data-phdrop],[data-phflat],[data-phtake],#phmap');if(!t)return;
  const d=t.dataset;
  if(d.phmode){mode(d.phmode==='1');render();return}
  if(d.phtab){U.tab=d.phtab;render();return}
  if(d.phsel){U.sel[d.phsel]=d.val;render();return}
  if(d.ph){set(d.ph,d.val);return}
  if(d.phlens){set('pick',d.phlens);return}
  if(d.phgo){goTo(cur+ +d.phgo);return}
  if('phown' in d){const x=now();if(!d.val)delete x.own;else x.own??=Object.fromEntries(FILT.map(k=>[k,P[k]]));U.find=undefined;render();return}
  if('phcopy' in d){const l=picked().filter(x=>x!==now());for(const x of l)x.own={...now().own};render();toast('Zkopírováno na '+fotky(l.length));return}
  if('phdrop' in d){if(!d.sure){d.sure=1;t.textContent='Opravdu zrušit?';return}for(const x of LIST)delete x.own;render();return}
  if('phtake' in d){for(const k in WHO)P[k]=who(now(),k).own||P[k];save();render();return}
  if(d.phrot){now().rot=+d.phrot;render();return}
  if('phflat' in d){level(0);render();return}
  if('phmid' in d){const b=box();b.x=(1-b.w)/2;b.y=(1-b.h)/2;place();return}
  if('phdir' in d){api('dir',{dir:P.dir}).then(r=>{if(r)set('dir',r.replace(/\\$/,'')+'\\')});return}
  if(t.id==='phmap'){const r=t.getBoundingClientRect();now().spot=[(ev.clientX-r.left)/r.width,(ev.clientY-r.top)/r.height];place();look();return}
  if(d.phcur&&!ev.target.matches('input'))goTo(+d.phcur)
});
document.addEventListener('change',ev=>{
  const t=ev.target,d=t.dataset;
  if(d.phon!==undefined){LIST[d.phon].on=t.checked;render()}
  else if('phall' in d){for(const x of LIST)x.on=t.checked;render()}
  else if(d.phchk)set(d.phchk,t.checked);
  else if(d.phnum)set(d.phnum,+Math.max(+t.min,Math.min(+t.max,+t.value||DEF[d.phnum])).toFixed(t.step?1:0));
  else if(t.id==='phdeg'){level(+t.value);render()}
  else if(t.id==='phdir'){const v=t.value.trim();if(/^([a-z]:|\\\\)/i.test(v))set('dir',v.replace(/\\*$/,'')+'\\');else render()}
});
let later;
document.addEventListener('input',ev=>{
  if(ev.target.id==='phfind'){U.find=ev.target.value;$('#phfound').innerHTML=its(now(),()=>found(U.find));return}
  if(ev.target.id==='phtilt'){level(+ev.target.value);return}
  const own=ev.target.dataset.phtext;
  if(own){P[own]=ev.target.value.trim();save();$('#phends').innerHTML=ends(now());$('[data-phsel=fmt][data-val=meta] span').textContent=metaText();return}
  const t=ev.target,k=/^ph-(.+)$/.exec(t.id)?.[1];if(!k)return;
  const o=at(k);o[k]=+t.value;save();
  const b=t.closest('.slider').querySelector('.slider-top b');b.textContent=(+t.min<0&&o[k]>0?'+':'')+o[k]+b.textContent.replace(/^[+-]?\d+/,'');
  if(U.tab==='filt'){clearTimeout(later);later=setTimeout(look,150)}
  if(k==='q'){$('#phkb').textContent=size(guess(now()).kb*learned('photo size '+P.fmt));if($('#phall'))$('#phall').textContent=size(est().kb)}
  if($('#phout')&&now().w){const d=dims();$('#phout').textContent=px(d.W,d.H)}
});
function level(v){
  const x=now(),t=Math.round(v*10)/10||0;x.tilt=Math.max(-15,Math.min(15,t));if(t!==x.tilt)toast('Srovnat jde nejvýš o 15°');
  $('#phlevel').style.cssText=frame(x);$('#phimg').style.cssText=lay(x);$('#phdeg').value=x.tilt;$('#phleft').textContent=stays(x);
}
// a line drawn over the photo: how far it is from the nearest axis is how far the photo has to turn back
let ruler=null;
const unrule=()=>{for(const l of ruler?.c.querySelectorAll('line')||[])l.removeAttribute('x2');ruler=null};
document.addEventListener('pointerdown',ev=>{const c=ev.target.closest('#phlevel');if(!c||ev.button||!now().w)return;
  ruler={c,X:ev.clientX,Y:ev.clientY};c.setPointerCapture(ev.pointerId)});
document.addEventListener('pointermove',ev=>{if(!ruler)return;if(!ev.buttons)return unrule();const r=ruler.c.getBoundingClientRect(),p={x1:ruler.X-r.left,y1:ruler.Y-r.top,x2:ev.clientX-r.left,y2:ev.clientY-r.top};
  for(const l of ruler.c.querySelectorAll('line'))for(const k in p)l.setAttribute(k,p[k])});
for(const e of ['pointerup','pointercancel'])document.addEventListener(e,ev=>{if(!ruler)return;
  const x=ev.clientX-ruler.X,y=ev.clientY-ruler.Y,a=Math.atan2(y,x)*180/Math.PI;ruler=null;
  if(e==='pointerup'&&U.tab+U.sel.size==='sizerot'&&Math.hypot(x,y)>=30){level(now().tilt-a+90*Math.round(a/90));$('#phtilt').focus({preventScroll:true})}render()});
let drag=null;
function shift(b,h,dx,dy,o=b){ // moves the frame or, by a corner, resizes it
  const cl=(v,a,z)=>Math.max(a,Math.min(z,v));
  if(!h){b.x=cl(o.x+dx,0,1-o.w);b.y=cl(o.y+dy,0,1-o.h);return}
  const L=h.includes('w'),T=h.includes('n'),mw=L?o.x+o.w:1-o.x,mh=T?o.y+o.h:1-o.y;
  let w=cl(o.w+(L?-dx:dx),.05,mw),H=cl(o.h+(T?-dy:dy),.05,mh);
  if(P.crop!=='free'){const q=o.h/o.w;w=Math.min(w,mh/q);H=w*q}
  const r=o.x+o.w,s=o.y+o.h,x=o.x,y=o.y;b.w=w;b.h=H;b.x=L?r-w:x;b.y=T?s-H:y;
}
document.addEventListener('pointerdown',ev=>{const c=ev.target.closest('#phbox');if(!c||ev.button)return;
  drag={h:ev.target.dataset.h,X:ev.clientX,Y:ev.clientY,r:$('#phcrop').getBoundingClientRect(),o:{...box()}};c.setPointerCapture(ev.pointerId)});
document.addEventListener('pointermove',ev=>{if(!drag)return;shift(box(),drag.h,(ev.clientX-drag.X)/drag.r.width,(ev.clientY-drag.Y)/drag.r.height,drag.o);place()});
for(const e of ['pointerup','pointercancel'])document.addEventListener(e,()=>{drag=null});
document.addEventListener('keydown',ev=>{
  if(ev.key==='Escape')unrule();
  const k={ArrowLeft:[-1,0],ArrowRight:[1,0],ArrowUp:[0,-1],ArrowDown:[0,1]}[ev.key];if(!k||!on)return;
  if(ev.target.id==='phbox'){ev.preventDefault();shift(box(),'',k[0]*.01,k[1]*.01,{...box()});place()}
  else if(U.tab==='basic'&&k[1]&&LIST.length&&!ev.target.matches('input:not([type=checkbox])')&&!ev.target.closest('.grip,.pop')){const n=cur+k[1];if(n<0||n>=LIST.length)return;ev.preventDefault();goTo(n);$('.phrow[aria-current=true]')?.scrollIntoView({block:'nearest'})}
});

return {get on(){return on},get any(){return picked().length>0},get key(){return 'photo'+U.tab+cur},get sel(){return U.sel[U.tab]},
  open,ask,mode,check,draw,parts:PIECES,head,swap,est,job,convert,part,ready:()=>!!picked().length,start(r){P.dir||=r.pics},text:()=>'Převést '+fotky(picked().length),
  test:{lens,match,found,get DB(){return DB},get P(){return P},get LIST(){return LIST},order,outDir,outName,dims,box,set,look,who}};
})();
