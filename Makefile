ELF := target/release/c350-os
BIN := target/release/c350-os.bin
MAX_FLASH := 1048576

.PHONY: all elf bin size test clean

all: size

elf:
	cargo build --release -p c350-os

bin: elf
	objcopy -O binary $(ELF) $(BIN)

size: bin
	@SZ=$$(wc -c < $(BIN)); \
	echo "Firmware image: $(BIN) ($$SZ / $(MAX_FLASH) bytes)"; \
	if [ "$$SZ" -gt "$(MAX_FLASH)" ]; then \
		echo "ERROR: Firmware exceeds 1 MB C350 internal flash!"; \
		exit 1; \
	fi

test:
	cargo test --lib --workspace

clean:
	cargo clean
