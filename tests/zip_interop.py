# SPDX-License-Identifier: GPL-3.0-or-later
"""Reference ZIP fixtures generated with Python's standard library."""
import io
import subprocess
import sys
import zipfile

binary=sys.argv[1]
for method in (zipfile.ZIP_STORED, zipfile.ZIP_DEFLATED):
    data=io.BytesIO()
    with zipfile.ZipFile(data,"w",compression=method) as z:
        z.writestr("docs/note.txt",b"hello world")
        z.writestr("second.txt",b"another file")
    result=subprocess.run([binary,"list-zip"],input=data.getvalue(),capture_output=True,check=True)
    lines=result.stdout.decode().splitlines()
    assert lines[0]=="entries=2 scope=zip-inventory content_verified=false",lines
    assert "size=11 " in lines[1] and 'name="docs/note.txt"' in lines[1],lines
    assert "size=12 " in lines[2] and 'name="second.txt"' in lines[2],lines
    assert all(f"method={method} " in line for line in lines[1:]),lines
print("Python ZIP stored/deflated inventory interoperability passed")
