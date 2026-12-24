app-id := "io.github.editcosmic.EditCOSMIC"
bin-name := "editcosmic"

prefix := env_var_or_default("HOME", "/root") + "/.local"
bin-dir := prefix + "/bin"
desktop-dir := prefix + "/share/applications"
icon-dir := prefix + "/share/icons/hicolor/scalable/apps"

# Default recipe: type-check and build release binary
default: build-release

# Check compilation without producing a binary
check:
    cargo check

# Run unit tests
test:
    cargo test

# Run in debug mode (pass optional file paths)
run *args:
    cargo run -- {{args}}

# Build optimized release binary
build-release:
    cargo build --release

# Build and install EditCOSMIC into ~/.local for COSMIC launcher & "Open With"
install: build-release
    install -Dm0755 "target/release/{{bin-name}}" "{{bin-dir}}/{{bin-name}}"
    install -Dm0644 "res/{{app-id}}.desktop" "{{desktop-dir}}/{{app-id}}.desktop"
    install -Dm0644 "res/{{app-id}}.svg" "{{icon-dir}}/{{app-id}}.svg"
    -update-desktop-database "{{desktop-dir}}" 2>/dev/null || true
    -gtk-update-icon-cache -f -t "{{prefix}}/share/icons/hicolor" 2>/dev/null || true
    @echo "Installed EditCOSMIC to {{bin-dir}}/{{bin-name}}"
    @echo "Ensure {{bin-dir}} is in your PATH so COSMIC Launcher can find it."

# Remove installed binary, desktop file, and icon
uninstall:
    rm -f "{{bin-dir}}/{{bin-name}}"
    rm -f "{{desktop-dir}}/{{app-id}}.desktop"
    rm -f "{{icon-dir}}/{{app-id}}.svg"
    -update-desktop-database "{{desktop-dir}}" 2>/dev/null || true
    @echo "Uninstalled EditCOSMIC."
