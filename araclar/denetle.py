"""Derlenen exe'de Windows'ta açılışta çökmeye yol açan adres düzeltmesi var mı?

64 bit bir exe'de yalnızca 64 bitlik (tür 10) düzeltme olmalıdır. Eski MinGW bağlayıcısı
yeni Rust sürümlerinin iş parçacığı verisine yanlışlıkla 32 bitlik (tür 3) düzeltme yazar;
program varsayılan adresten farklı bir yere yüklenince çöker (0.5.0 ve 0.5.1'de oldu).
"""
import struct
import sys

d = open(sys.argv[1], "rb").read()
pe = struct.unpack_from("<I", d, 0x3C)[0]
count = struct.unpack_from("<H", d, pe + 6)[0]
opt = pe + 24
table = opt + struct.unpack_from("<H", d, pe + 20)[0]
sections = [struct.unpack_from("<4I", d, table + 40 * i + 8) for i in range(count)]
rva, size = struct.unpack_from("<2I", d, opt + 112 + 5 * 8)
pos = next(rp + rva - va for vs, va, rs, rp in sections if va <= rva < va + rs)
end, types = pos + size, {}
while pos < end:
    page, block = struct.unpack_from("<2I", d, pos)
    if block < 8:
        break
    for i in range(8, block, 2):
        t = struct.unpack_from("<H", d, pos + i)[0] >> 12
        types[t] = types.get(t, 0) + 1
    pos += block
print("düzeltmeler:", types)
if set(types) - {0, 10} or not types.get(10):
    sys.exit("HATA: exe bazı bilgisayarlarda açılmaz, yayınlanmadı.")
