"""Musique d'Ultimate : .ogg Opus (ffmpeg libopus, CBR, trames de 20 ms, 48 kHz) -> .lopus (en-tête Namco « OPUS » +
NX Opus, comme VGAudio NxOpusWriter, HeaderType Namco) -> .nus3audio (une piste, nom du fichier du jeu).
L'état final du codeur de plage (« final range ») de chaque trame est recalculé en décodant avec libopus.
usage : python3 lopus.py <entrée.opus> <nb échantillons> <début boucle> <fin boucle> <nom bgm_...> <sortie.nus3audio>"""
import ctypes, os, struct, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import nus3  # noqa: E402

src, total, ls, le, nom, out = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4]), sys.argv[5], sys.argv[6]
d = open(src, 'rb').read()
paquets, cur, o = [], b'', 0
while o < len(d):
    assert d[o:o + 4] == b'OggS', 'page Ogg'
    nseg = d[o + 26]
    lac = d[o + 27:o + 27 + nseg]
    p = o + 27 + nseg
    for l in lac:
        cur += d[p:p + l]
        p += l
        if l < 255:
            paquets.append(cur)
            cur = b''
    o = p
assert paquets[0][:8] == b'OpusHead' and paquets[1][:8] == b'OpusTags'
can = paquets[0][9]
preskip = struct.unpack_from('<H', paquets[0], 10)[0]
rate = 48000
trames = paquets[2:]
lens = {len(t) for t in trames}
print('canaux', can, 'pré-saut', preskip, 'trames', len(trames), 'tailles', sorted(lens)[:5])

# état final du décodeur de plage (OPUS_GET_FINAL_RANGE = 4031)
lib = ctypes.CDLL('libopus.so.0')
err = ctypes.c_int()
lib.opus_decoder_create.restype = ctypes.c_void_p
dec = lib.opus_decoder_create(rate, can, ctypes.byref(err))
assert err.value == 0
pcm = (ctypes.c_int16 * (5760 * can))()
fr = ctypes.c_uint32()
ranges = []
for t in trames:
    n = lib.opus_decode(ctypes.c_void_p(dec), t, len(t), pcm, 5760, 0)
    assert n > 0, n
    lib.opus_decoder_ctl(ctypes.c_void_p(dec), 4031, ctypes.byref(fr))
    ranges.append(fr.value)

data = b''.join(struct.pack('>II', len(t), r) + t for t, r in zip(trames, ranges))
flen = len(trames[0]) if len(lens) == 1 else 0
std = struct.pack('<IIBBhIIIIhh', 0x80000001, 0x18, 0, can, (flen + 8) if flen else 0, rate, 0x20, 0, 0, preskip, 0)
std += struct.pack('<II', 0x80000004, len(data))
assert len(std) == 0x28
nam = b'OPUS' + struct.pack('>IIIIIIIII', 0, total, can, rate, ls, le, 0x10, 0x40, len(std) + len(data))
nam += b'\0' * (0x40 - len(nam))
lopus = nam + std + data
open(out + '.lopus', 'wb').write(lopus)
nus3.write(out, [(0, nom, lopus)])
print('lopus', len(lopus), 'octets ; nus3audio', os.path.getsize(out), [t[:3] for t in nus3.read(out)])
