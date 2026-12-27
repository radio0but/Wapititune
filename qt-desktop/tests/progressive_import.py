#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Native offscreen Qt progressive preview: synthetic silence, muted audio."""
import hashlib,json,os,pathlib,struct,subprocess,tempfile,zlib
from smoke import ROOT,BIN,fixture
def png():
    def chunk(name,body):return struct.pack(">I",len(body))+name+body+struct.pack(">I",zlib.crc32(name+body)&0xffffffff)
    return b"\x89PNG\r\n\x1a\n"+chunk(b"IHDR",struct.pack(">IIBBBBB",1,1,8,2,0,0,0))+chunk(b"IDAT",zlib.compress(b"\x00\x12\x78\xf0"))+chunk(b"IEND",b"")
with tempfile.TemporaryDirectory(prefix="wapititune-qt-progressive-") as td:
    d=pathlib.Path(td);music=d/"music";music.mkdir();management=d/"management";management.mkdir()
    old=d/"old";old.mkdir();fixture(old/"old.wav","Prior library","Existing","Synthetic",2001,1)
    prior=d/"previous.sqlite"
    subprocess.run([str(ROOT/"target/debug/rockdock"),"import-folder",str(old),str(prior)],check=True,stdout=subprocess.DEVNULL)
    before=hashlib.sha256(prior.read_bytes()).hexdigest()
    fixture(music/"000.wav","First playable","Fictional","Synthetic",2001,1)
    (music/"cover.png").write_bytes(png())
    # Enough exceptional files to keep the real scanner active while the
    # offscreen QML validates first-row/album/artwork/explicit playback.
    # They are synthetic invalid bytes, not media and no network access.
    for i in range(1,200):
        (music/f"{i:03}.mp3").write_bytes(b"synthetic invalid MP3")
    for i in range(200,220):
        fixture(music/f"{i:03}.wav",f"Track {i}","Fictional","Synthetic",2001,i)
    long_music=d/"long-music";long_music.mkdir()
    (long_music/"cover.png").write_bytes(png())
    for i in range(150):fixture(long_music/f"{i:04}.wav",f"Long track {i:03}","Fictional","Synthetic",2001,i+1)
    for i in range(150,350):(long_music/f"{i:04}.mp3").write_bytes(b"synthetic invalid MP3")
    for cancel,continuous in ((True,False),(False,False),(True,True)):
        dest=management/f"test-{cancel}-{continuous}.itl"
        env=os.environ|{"QT_QPA_PLATFORM":"offscreen","QT_QUICK_BACKEND":"software","QT_QUICK_CONTROLS_STYLE":"Fusion",
            "XDG_CONFIG_HOME":str(d/f"config-{cancel}-{continuous}"),"XDG_CACHE_HOME":str(d/f"cache-{cancel}-{continuous}"),
            "ROCKDOCK_QT_CAPTURE_MODE":"progressive-import","ROCKDOCK_QT_CAPTURE":str(d/f"capture-{cancel}-{continuous}.png"),
            "ROCKDOCK_QT_FOLDER_CHOICE":json.dumps(dict(source=str(long_music if continuous else music),dest=str(dest),cancel=cancel,continuous=continuous))}
        result=subprocess.run([str(BIN),str(prior)],env=env,capture_output=True,text=True,timeout=60)
        print(result.stdout,result.stderr)
        assert result.returncode==0,result.returncode
        assert "PROGRESSIVE_FIRST_ROW_MS" in result.stderr
        assert "PROGRESSIVE_ALBUM_ART_PLAYING_MS" in result.stderr
        assert "PROGRESSIVE_DONE_MS" in result.stderr
        if continuous: assert "PROGRESSIVE_CONTINUOUS_OK" in result.stderr
        assert dest.exists()!=cancel
        assert hashlib.sha256(prior.read_bytes()).hexdigest()==before
    print("Offscreen Qt preview: first playable and album/art before final, explicit muted playback, cancel and commit; prior catalog unchanged.")
