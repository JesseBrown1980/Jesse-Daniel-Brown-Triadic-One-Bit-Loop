"""Independent integer replay and SHA256 integrity envelope; not a signature."""
import hashlib
import hmac
from pathlib import Path

packet = Path("target/omega-packet.bin").read_bytes()
displacement = [0] * 60
for j in range(4096):
    for i in range(60):
        v = 1 if i == j % 60 else (i + j) % 3
        displacement[i] = (displacement[i] + (v if j % 7 < 3 else -v)) % 3
expected = bytes(sum(displacement[i+k]*3**k for k in range(5))
                 for i in range(0,60,5)) + (4096).to_bytes(8,"little")
assert packet == expected
domain = b"TRITBIT-OMEGA60-V1\x00"
def digest(body):
    return hashlib.sha256(domain + body).digest()
def verify(envelope, trusted_digest):
    return (len(envelope) == 52
            and hmac.compare_digest(envelope[20:], trusted_digest)
            and hmac.compare_digest(digest(envelope[:20]), trusted_digest))
anchor = digest(expected)
envelope = packet + digest(packet)
assert verify(envelope, anchor)
for i in range(416):
    corrupt = bytearray(envelope)
    corrupt[i//8] ^= 1 << (i%8)
    assert not verify(corrupt, anchor)
assert not verify(envelope[:-1], anchor)
assert not verify(envelope+b"\x00", anchor)
changed = bytes([packet[0]^1])+packet[1:]
assert not verify(changed+digest(changed), anchor)
Path("target/omega-receipt.bin").write_bytes(envelope)
print("OMEGA60 PASS", anchor.hex(), "416 bit flips rejected")
