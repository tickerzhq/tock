import {readFile} from "node:fs/promises";
import {join} from "node:path";
import {ImageResponse} from "next/og";
import sharp from "sharp";
import {things} from "./Plate";

// The share card every Labs page gets, 1200 x 630, made at build time the way tock's are (site/src/lib/card.tsx): the
// page's carved object and its headline in Marcellus, on Labs' pale ground, with the Tickerz mark. next/og cannot read
// AVIF, so sharp lays the words over the object and writes a JPEG.
export const size={width:1200,height:630};
export const contentType="image/jpeg";
type Page=keyof typeof things;
// The paper ground and ink of tokens.css in hex: next/og reads no CSS variables. tests/mark.test.mjs holds them to it.
export const GROUND="#F3F5F9",INK="#101622";
const PLACE:Record<Page,{size:number;left:number;top:number}>={
  "/":{size:660,left:530,top:-15},
  "/inheritance":{size:800,left:430,top:-30},
  "/methods":{size:700,left:560,top:-40},
  "/quant":{size:800,left:450,top:-80},
  "/distance":{size:760,left:470,top:-40},
  "/proven":{size:640,left:580,top:-5},
};
const root=(...p:string[])=>join(process.cwd(),...p);
const font=readFile(root("fonts/Marcellus-400.woff"));

export const alt=(page:Page)=>`Tickerz Labs. ${things[page][3]} ${things[page][2]}.`;
export async function card(page:Page){
  const [object,,,line]=things[page],{size:side,left,top}=PLACE[page];
  const x=Math.max(0,-left),y=Math.max(0,-top);
  const art=await sharp(await sharp(root("public/objects",`${object}-1500.avif`)).resize(side,side).png().toBuffer())
    .extract({left:x,top:y,width:Math.min(side-x,size.width-Math.max(0,left)),height:Math.min(side-y,size.height-Math.max(0,top))}).png().toBuffer();
  const mark=`data:image/svg+xml;base64,${(await readFile(root("public/mark.svg"),"utf8").then(s=>Buffer.from(s.replaceAll("#EBEBEB",INK)).toString("base64")))}`;
  const words=Buffer.from(await new ImageResponse(
    <div style={{width:"100%",height:"100%",display:"flex",flexDirection:"column",justifyContent:"space-between",padding:"56px 64px",color:INK,fontFamily:"Marcellus"}}>
      <div style={{display:"flex",alignItems:"center",gap:18}}><img src={mark} width={78} height={50} alt=""/><span style={{fontSize:46,letterSpacing:"-0.02em"}}>Labs</span></div>
      <div style={{display:"flex",width:500,fontSize:92,lineHeight:.98,letterSpacing:"-0.03em"}}>{line}</div>
    </div>,{...size,fonts:[{name:"Marcellus",data:await font,weight:400}]}).arrayBuffer());
  const jpeg=await sharp({create:{...size,channels:3,background:GROUND}}).composite([{input:art,left:Math.max(0,left),top:Math.max(0,top)},{input:words}]).jpeg({quality:90,chromaSubsampling:"4:4:4",mozjpeg:true}).toBuffer();
  return new Response(new Uint8Array(jpeg),{headers:{"Content-Type":contentType}});
}
