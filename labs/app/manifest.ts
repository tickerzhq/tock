import type {MetadataRoute} from "next";
import {GROUND} from "./card";
// The icons are tickerz.com's own files, copied (tests/mark.test.mjs).
export default function manifest():MetadataRoute.Manifest{
  return {id:"/",name:"Tickerz Labs",short_name:"Labs",description:"Tests how intelligence passes from one AI to another.",start_url:"/",scope:"/",display:"standalone",background_color:GROUND,theme_color:GROUND,
    icons:[["192x192","any"],["512x512","any"],["maskable-192x192","maskable"],["maskable-512x512","maskable"]].map(([name,purpose])=>({src:`/icons/${name}.png`,sizes:name.replace("maskable-",""),type:"image/png",purpose:purpose as "any"|"maskable"}))};
}
