// Materializes AI Coordinator binary assets from ai-coordinator-icons.json.
// Palette PNG icons are converted to RGBA: Tauri generate_context!() panics
// on palette icons ("icon ... is not RGBA").
import { readFileSync, writeFileSync, mkdirSync, existsSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { inflateSync, deflateSync } from "node:zlib";
const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const manifest = JSON.parse(readFileSync(join(root, "scripts/ai-coordinator-icons.json"), "utf8"));
const CRC = Array.from({length:256},(_,n)=>{let c=n;for(let k=0;k<8;k++)c=c&1?0xedb88320^(c>>>1):c>>>1;return c>>>0;});
function crc32(b){let c=0xffffffff;for(const x of b)c=CRC[(c^x)&0xff]^(c>>>8);return (c^0xffffffff)>>>0;}
function chunk(t,d){const l=Buffer.alloc(4);l.writeUInt32BE(d.length);const body=Buffer.concat([Buffer.from(t,"ascii"),d]);const c=Buffer.alloc(4);c.writeUInt32BE(crc32(body));return Buffer.concat([l,body,c]);}
function toRgba(buf){
  if(buf.readUInt32BE(0)!==0x89504e47)return buf;
  let off=8,w=0,h=0,bd=0,ct=-1,pal=null,trns=null;const idat=[];
  while(off<buf.length){const len=buf.readUInt32BE(off),type=buf.toString("ascii",off+4,off+8),data=buf.subarray(off+8,off+8+len);
    if(type==="IHDR"){w=data.readUInt32BE(0);h=data.readUInt32BE(4);bd=data[8];ct=data[9];}
    else if(type==="PLTE")pal=data;else if(type==="tRNS")trns=data;else if(type==="IDAT")idat.push(data);
    off+=12+len;}
  if(ct!==3||bd!==8||!pal)return buf;
  const raw=inflateSync(Buffer.concat(idat)),stride=w+1,px=Buffer.alloc(w*h);
  for(let y=0;y<h;y++){const f=raw[y*stride],row=raw.subarray(y*stride+1,(y+1)*stride),out=px.subarray(y*w,(y+1)*w),prev=y?px.subarray((y-1)*w,y*w):null;
    for(let x=0;x<w;x++){const a=x?out[x-1]:0,b=prev?prev[x]:0,c=x&&prev?prev[x-1]:0;let v=row[x];
      if(f===1)v=(v+a)&0xff;else if(f===2)v=(v+b)&0xff;else if(f===3)v=(v+((a+b)>>1))&0xff;
      else if(f===4){const p=a+b-c,pa=Math.abs(p-a),pb=Math.abs(p-b),pc=Math.abs(p-c);v=(v+(pa<=pb&&pa<=pc?a:pb<=pc?b:c))&0xff;}
      out[x]=v;}}
  const rgba=Buffer.alloc(h*(w*4+1));
  for(let y=0;y<h;y++){const dst=y*(w*4+1);rgba[dst]=0;
    for(let x=0;x<w;x++){const i=px[y*w+x],o=dst+1+x*4;rgba[o]=pal[i*3];rgba[o+1]=pal[i*3+1];rgba[o+2]=pal[i*3+2];rgba[o+3]=trns&&i<trns.length?trns[i]:255;}}
  const ihdr=Buffer.alloc(13);ihdr.writeUInt32BE(w,0);ihdr.writeUInt32BE(h,4);ihdr[8]=8;ihdr[9]=6;
  return Buffer.concat([buf.subarray(0,8),chunk("IHDR",ihdr),chunk("IDAT",deflateSync(rgba,{level:9})),chunk("IEND",Buffer.alloc(0))]);
}
let written=0;
for(const [rel,b64] of Object.entries(manifest)){
  const dest=join(root,rel);let buf=Buffer.from(b64,"base64");
  if(rel.startsWith("src-tauri/icons/")&&rel.endsWith(".png"))buf=toRgba(buf);
  if(existsSync(dest)&&readFileSync(dest).equals(buf))continue;
  mkdirSync(dirname(dest),{recursive:true});writeFileSync(dest,buf);written++;
}
console.log(`ai-coordinator icons: ${written} written, ${Object.keys(manifest).length} total`);
