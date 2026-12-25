{
  lib,
  rustPlatform,
  fetchFromGitHub,
  pkg-config,
  alsa-lib,
  libxkbcommon,
  udev,
  wayland,
  xorg,
  autoPatchelfHook,
}:

rustPlatform.buildRustPackage rec {
  pname = "mn-adv";
  version = "0.1.0";

  src = fetchFromGitHub {
    owner = "wawe-llc";
    repo = "mn-adv";
    rev = "v${version}";
    # Replace with the actual nix-prefetch-url / lib.fakeHash output when submitting to nixpkgs.
    hash = lib.fakeHash;
  };

  cargoHash = lib.fakeHash;
  cargoBuildFlags = [ "-p" "mn-adv-engine" "--bin" "mn-adv" ];

  nativeBuildInputs = [
    pkg-config
    autoPatchelfHook
  ];

  buildInputs = [
    alsa-lib
    libxkbcommon
    udev
    wayland
    xorg.libX11
    xorg.libXcursor
    xorg.libXi
    xorg.libXrandr
  ];

  runtimeDependencies = [
    wayland
    libxkbcommon
    xorg.libX11
    xorg.libXcursor
    xorg.libXi
    xorg.libXrandr
  ];

  doCheck = false;

  postInstall = ''
    mkdir -p $out/lib/mn-adv $out/share/applications $out/share/metainfo $out/share/icons/hicolor/512x512/apps
    mv $out/bin/mn-adv $out/lib/mn-adv/mn-adv
    cp examples/mongolian-wind-demo/game.toml $out/lib/mn-adv/
    cp -r examples/mongolian-wind-demo/assets $out/lib/mn-adv/
    ln -s $out/lib/mn-adv/mn-adv $out/bin/mn-adv
    install -Dm644 packaging/linux/jp.wawe.MongolianWind.desktop $out/share/applications/
    install -Dm644 packaging/linux/jp.wawe.MongolianWind.metainfo.xml $out/share/metainfo/
    install -Dm644 examples/mongolian-wind-demo/icon.png $out/share/icons/hicolor/512x512/apps/jp.wawe.MongolianWind.png
  '';

  meta = with lib; {
    description = "Mongolian Wind Chapters 1-2 Demo powered by the Rust/Bevy mn-adv ADV engine";
    homepage = "https://github.com/wawe-llc/mn-adv";
    license = [ licenses.mit licenses.asl20 licenses.unfreeRedistributable ];
    platforms = [ "x86_64-linux" ];
    mainProgram = "mn-adv";
  };
}
