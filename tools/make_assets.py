#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, deterministic)."""
from PIL import Image, ImageDraw, ImageFont
import os
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..")
ACCENT="#4ade80"; TITLE="Refund Tracker"; N="ARA 1511"; UI="refund ticket rail"
def font(s):
    for p in ["/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf","/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"]:
        if os.path.exists(p): return ImageFont.truetype(p,s)
    return ImageFont.load_default()
def frame(progress=1.0):
    im=Image.new("RGB",(1200,675),(11,15,23)); d=ImageDraw.Draw(im,"RGBA")
    d.ellipse([820,-260,1420,340],fill=ACCENT+"55")
    d.rounded_rectangle([60,50,1140,300],radius=34,fill=(255,255,255,18),outline=(255,255,255,45),width=2)
    d.text((95,82),N+"  ·  "+UI.upper(),font=font(22),fill=ACCENT)
    d.text((95,122),TITLE,font=font(54),fill=(244,247,251))
    d.text((95,205),"Local & private · EN / PT / ES · 127.0.0.1:15110",font=font(26),fill=(167,179,196))
    for i,(v,l) in enumerate([("100%","local"),("3","languages"),("0","cloud")]):
        x=60+i*370; d.rounded_rectangle([x,340,x+340,500],radius=28,fill=(255,255,255,16),outline=(255,255,255,40),width=2)
        d.text((x+32,372),v,font=font(58),fill=ACCENT); d.text((x+32,448),l.upper(),font=font(20),fill=(167,179,196))
    d.rounded_rectangle([60,545,1140,585],radius=20,fill=(255,255,255,22))
    d.rounded_rectangle([60,545,60+int(1080*progress),585],radius=20,fill=ACCENT)
    return im
def main():
    os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
    frame(1.0).save(os.path.join(ROOT,"assets","print.png"))
    frames=[frame(p/9) for p in range(10)]
    frames[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=frames[1:],duration=140,loop=0)
if __name__=="__main__": main()
