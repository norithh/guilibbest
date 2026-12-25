import os, socket, struct, time


class Pointer:
    def __init__(self):
        path = os.path.join(os.environ["XDG_RUNTIME_DIR"], os.environ["WAYLAND_DISPLAY"])
        self.sock = socket.socket(socket.AF_UNIX)
        self.sock.connect(path)
        self.buffer = b""
        self.send(1, 1, struct.pack("I", 2))
        self.send(1, 0, struct.pack("I", 3))
        name = None
        while True:
            obj, opcode, body = self.recv()
            if obj == 3:
                break
            if obj == 2 and opcode == 0:
                number, size = struct.unpack_from("II", body)
                if body[8 : 8 + size - 1] == b"zwlr_virtual_pointer_manager_v1":
                    name = number
        if name is None:
            raise SystemExit("compositor has no virtual pointer")
        interface = b"zwlr_virtual_pointer_manager_v1\0"
        padded = interface.ljust((len(interface) + 3) & ~3, b"\0")
        self.send(2, 0, struct.pack("II", name, len(interface)) + padded + struct.pack("II", 1, 4))
        self.send(4, 0, struct.pack("II", 0, 5))

    def send(self, obj, opcode, body=b""):
        self.sock.sendall(struct.pack("II", obj, (8 + len(body)) << 16 | opcode) + body)

    def recv(self):
        while len(self.buffer) < 8 or len(self.buffer) < struct.unpack_from("I", self.buffer, 4)[0] >> 16:
            self.buffer += self.sock.recv(4096)
        obj, word = struct.unpack_from("II", self.buffer)
        body, self.buffer = self.buffer[8 : word >> 16], self.buffer[word >> 16 :]
        return obj, word & 0xFFFF, body

    def now(self):
        return int(time.monotonic() * 1000) & 0xFFFFFFFF

    def move(self, x, y, width, height):
        self.send(5, 1, struct.pack("IIIII", self.now(), int(x), int(y), width, height))
        self.send(5, 4)

    def click(self):
        for state in (1, 0):
            self.send(5, 2, struct.pack("III", self.now(), 0x110, state))
            self.send(5, 4)

    def scroll(self, notches):
        self.send(5, 5, struct.pack("I", 0))
        self.send(5, 7, struct.pack("IIii", self.now(), 0, notches * 15 * 256, notches))
        self.send(5, 4)
