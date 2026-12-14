"""Optional rebuild: python font_build.py path/to/Inter.ttf. OFL in assets/CREDITS.txt."""
from PIL import ImageFont
from pathlib import Path
import sys,struct
entries=bytearray()
pixels=bytearray()
# Latin-1, Latin Extended A, Greek, Cyrillic and frequent punctuation.
chars=sorted(set(range(32,127))|set(range(160,384))|set(range(0x391,0x3cf))|set(range(0x400,0x460))|set(map(ord,"∞•·‘’“”…–—−×÷™®©↑↓←→›‹")))
for weight in (560,735):
 f=ImageFont.truetype(sys.argv[1],44)
 f.set_variation_by_axes([18,weight])
 for c in chars:
  a=chr(c)
  mask,(l,t)=f.getmask2(a,mode="L",anchor="ls")
  w,h=mask.size
  entries+=struct.pack('<HIbbBBH',c,len(pixels),l,t,w,h,round(f.getlength(a)*64))
  pixels+=bytes(mask)
Path(__file__).with_name('lettering.bin').write_bytes(struct.pack('<H',len(chars))+entries+pixels)
print(len(chars),len(pixels))
