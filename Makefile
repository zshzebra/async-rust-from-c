TARGET = embassy-c
RUST_LIB = target/debug/libembassy_c.a

all: $(TARGET)

$(RUST_LIB): src/lib.rs Cargo.toml
	cargo build

$(TARGET): main.c $(RUST_LIB)
	cc main.c $(RUST_LIB) -lpthread -ldl -lm -o $(TARGET)

clean:
	cargo clean
	rm -f $(TARGET)

.PHONY: all clean
