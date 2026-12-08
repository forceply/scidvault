"""Exercise synthetic SI5 name and lifecycle data, independent of Rust."""
import argparse
import hashlib
import json
import struct
from pathlib import Path


def parse_names(raw):
    names = [[], [], [], []]
    info = []
    pos = 0
    while pos < len(raw):
        word = 0
        for shift in range(0, 64, 7):
            byte = raw[pos]
            pos += 1
            word += (byte & 127) * (2 ** shift)
            if byte < 128:
                break
        else:
            raise ValueError("invalid varint")
        length, kind = divmod(word, 8)
        data = raw[pos:pos + length]
        assert len(data) == length
        pos += length
        (info if kind == 4 else names[kind]).append(data)
    return names, info


def encode_entry(kind, data):
    word = len(data) * 8 + kind
    result = bytearray()
    while word >= 128:
        result.append(word % 128 + 128)
        word //= 128
    result.append(word)
    return bytes(result) + data


def mutate(path):
    # Only the generated independent test database is modified.
    names_path = path.with_suffix(".sn5")
    raw = names_path.read_bytes()
    names, info = parse_names(raw)
    assert [b"descriptionfirst", b"type7", b"descriptionsecond",
            b"flag1tactics", b"description"] == info[-5:]
    index = bytearray(path.read_bytes())
    word = struct.unpack_from("<I", index, 56)[0]
    existing_id = word % (2 ** 28)
    duplicate_id = len(names[0])
    long_name = ("é棋" * 200).encode()
    with names_path.open("ab") as stream:
        stream.write(encode_entry(4, b"future-keyopaque"))
        stream.write(encode_entry(0, names[0][existing_id]))
        stream.write(encode_entry(4, b"descriptionfinal"))
        stream.write(encode_entry(0, long_name))
        stream.write(encode_entry(1, b"unused event"))
    struct.pack_into("<I", index, 56, word - existing_id + duplicate_id)
    path.write_bytes(index)


def verify(path, native, names_file, oracle_file, output):
    names, info = parse_names(path.with_suffix(".sn5").read_bytes())
    raw_names = [[], [], [], []]
    history = []
    latest = {}
    for line in names_file.read_text().splitlines():
        marker, *fields = line.split("\t")
        if marker == "N":
            kind, number = map(int, fields[:2])
            assert number == len(raw_names[kind])
            raw_names[kind].append(bytes.fromhex(fields[2]))
        elif marker == "D":
            history.append(bytes.fromhex(fields[0]))
        elif marker == "L":
            latest[fields[0]] = bytes.fromhex(fields[1])
        else:
            raise ValueError(line)
    assert raw_names == names
    assert history == info
    assert b"future-keyopaque" in history
    assert b"description" in history
    assert len(names[0][-1]) == 1000
    assert names[0][-2] in names[0][:-2]
    assert latest == {"description": b"final", "type": b"7", "flag1": b"tactics"}
    oracle_latest = {}
    oracle_flags = []
    for line in oracle_file.read_text().splitlines():
        marker, key, value = line.split("\t")
        if marker == "L":
            oracle_latest[key] = bytes.fromhex(value)
        elif marker == "F":
            assert int(key) == len(oracle_flags)
            assert value in ("0", "1")
            oracle_flags.append(int(value))
        else:
            raise ValueError(line)
    assert all(oracle_latest[key] == value for key, value in latest.items())
    assert all(not value for key, value in oracle_latest.items() if key not in latest)
    ids = []
    flags = []
    for line in native.read_text().splitlines():
        marker, *fields = line.split("\t")
        if marker == "G":
            ids.append(int(fields[0]))
        elif marker == "I":
            flags.append(bool(int(fields[7]) & 8))
    assert ids == list(range(5))
    assert flags == oracle_flags == [0, 1, 0, 0, 0]
    raw = path.read_bytes()
    assert (struct.unpack_from("<I", raw, 56)[0] & 0x0fffffff) == len(names[0]) - 2
    receipt = {
        "status": "physical-namebase-info-lifecycle-parity",
        "records": len(ids),
        "deleted_ids": [i for i, flag in enumerate(flags) if flag],
        "name_counts": [len(items) for items in names],
        "history": [value.hex() for value in history],
        "latest": {key: value.hex() for key, value in latest.items()},
        "long_name_bytes": len(names[0][-1]),
        "source_sha256": {suffix: hashlib.sha256(path.with_suffix(suffix).read_bytes()).hexdigest()
                          for suffix in (".si5", ".sn5", ".sg5")},
    }
    output.write_text(json.dumps(receipt, indent=2) + "\n")
    print(receipt)


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("mode", choices=["mutate", "verify"])
    parser.add_argument("paths", type=Path, nargs="+")
    args = parser.parse_args()
    if args.mode == "mutate":
        mutate(*args.paths)
    else:
        verify(*args.paths)
