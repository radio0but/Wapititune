#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Validate actual compact rendered chrome, not QML's scene coordinate map.

Run on a 900x600 DPR=1 window-chrome capture from isolated virtual Wayland.
The caller must separately verify the native click test/protocol exit.
This script does not edit the screenshot or operate a display.
"""
import argparse
import statistics
from PIL import Image

p=argparse.ArgumentParser()
p.add_argument("capture")
args=p.parse_args()
im=Image.open(args.capture).convert("RGBA")
assert im.size==(900,600), im.size
w,h=im.size
assert all(im.getpixel(c)[3]==0 for c in [(0,0),(w-1,0),(0,h-1),(w-1,h-1)]),"Rounded corners not transparent"
assert im.getpixel((w//2,h//2))[3]>=240,"Window center not opaque"

def contrast_bounds(box,minimum):
    x0,y0,x1,y1=box
    opaque=[im.getpixel((x,y)) for y in range(y0,y1) for x in range(x0,x1) if im.getpixel((x,y))[3]>=200]
    assert opaque,"Missing rendered region"
    bg=[statistics.median(v[i] for v in opaque) for i in range(3)]
    points=[(x,y) for y in range(y0,y1) for x in range(x0,x1)
            if im.getpixel((x,y))[3]>=200 and max(abs(im.getpixel((x,y))[i]-bg[i]) for i in range(3))>70]
    assert len(points)>=minimum,(box,len(points))
    bounds=(min(x for x,y in points),min(y for x,y in points),max(x for x,y in points),max(y for x,y in points))
    assert bounds[0]>x0 and bounds[1]>y0 and bounds[2]<x1-1 and bounds[3]<y1-1,("clipped glyph",box,bounds)
    return bounds,points

close,cross=contrast_bounds((w-48,12,w-3,52),20)
maximize,_=contrast_bounds((w-80,12,w-48,52),20)
minimize,_=contrast_bounds((w-113,12,w-80,52),8)
footer,_=contrast_bounds((5,h-42,w-10,h-2),80)
for box in (close,maximize):
    assert 6<=box[2]-box[0]+1<=22 and 6<=box[3]-box[1]+1<=22,box
assert 6<=minimize[2]-minimize[0]+1<=22 and 1<=minimize[3]-minimize[1]+1<=5,minimize
# The X requires both diagonal strokes, not merely any contrasting mark.
x0,y0,x1,y1=close
d1=sum(abs((x-x0)-(y-y0))<=1 for x,y in cross)
d2=sum(abs((x-x0)+(y-y0)-(x1-x0))<=1 for x,y in cross)
assert d1>=5 and d2>=5,("close diagonals missing",d1,d2)
assert footer[2]-footer[0]>=80 and footer[3]<h-3,footer
print("Rendered compact chrome PASS: close X",close,"maximize",maximize,
      "minimize",minimize,"footer",footer,"transparent corners")
