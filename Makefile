CC = clang
AR = ar
CFLAGS = -std=c17 -O3 -march=native -flto -funroll-loops -Wall -Wextra -pthread -Icore/include

CORE_SRC = core/src/format.c core/src/parser.c core/src/scanner.c core/src/treemap.c core/src/quadtree.c
CORE_OBJ = build/format.o build/parser.o build/scanner.o build/treemap.o build/quadtree.o
CORE_LIB = build/libnodecode.a

all: core desktop cli

core: $(CORE_LIB)

$(CORE_LIB): $(CORE_SRC) core/include/nodecode_core.h
	mkdir -p build
	$(CC) $(CFLAGS) -c core/src/format.c -o build/format.o
	$(CC) $(CFLAGS) -c core/src/parser.c -o build/parser.o
	$(CC) $(CFLAGS) -c core/src/scanner.c -o build/scanner.o
	$(CC) $(CFLAGS) -c core/src/treemap.c -o build/treemap.o
	$(CC) $(CFLAGS) -c core/src/quadtree.c -o build/quadtree.o
	$(AR) rcs $(CORE_LIB) $(CORE_OBJ)

desktop: $(CORE_LIB)
	cargo build --release --manifest-path crates/nodecode-desktop/Cargo.toml
	cp crates/nodecode-desktop/target/release/nodecode ./nodecode

cli: $(CORE_LIB)
	cargo build --release --manifest-path crates/nodecode-cli/Cargo.toml
	cp crates/nodecode-cli/target/release/nodecode-cli ./nodecode-cli

clean:
	rm -rf build target crates/nodecode-desktop/target crates/nodecode-cli/target nodecode nodecode-cli
