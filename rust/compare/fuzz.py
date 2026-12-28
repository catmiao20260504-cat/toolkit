import random,struct,subprocess
random.seed(1)
atoms=[bytes([i]) for i in range(256)]+[b'%',b'%4',b'%41',b'\xC0\x80',b'\xE0\x80\x80',b'\xED\xA0\x80',b'\xF0\x9F\x98\x80',b'<&>"\'',b'\xE4\xB8',b'\xF4\x90\x80\x80']*4
for r in range(20):
    d=b''
    for _ in range(10000):
        s=b''.join(random.choice(atoms) for _ in range(random.randint(0,24)))
        d+=struct.pack('<I',len(s))+s
    a=subprocess.run(['./c'],input=d,capture_output=True)
    b=subprocess.run(['../target/release/wx-encoding'],input=d,capture_output=True)
    if a.returncode or b.returncode or a.stdout!=b.stdout:
        print('round',r,a.returncode,b.returncode,a.stderr[:1500],b.stderr[:500]);break
else: print('200000 cases identical, no ASan errors')
for s in [b'\xC0\x80',b'\xE0\x80\x80',b'\xED\xA0\x80']:
    o=subprocess.run(['./c'],input=struct.pack('<I',len(s))+s,capture_output=True).stdout
    print(s,o[4:4+struct.unpack('<I',o[:4])[0]])
