# n1x-mirror (nix/n1x-mirror.py): one monitor's picture full-screen on another, through the
# ScreenCast portal (EXP-20261203-hq07fn).
{ stdenvNoCC, python3, wrapGAppsHook4, gobject-introspection, gtk4, gst_all_1, pipewire }:
let
  python = python3.withPackages (p: [ p.pygobject3 ]);
in
stdenvNoCC.mkDerivation {
  pname = "n1x-mirror";
  version = "0.1";
  dontUnpack = true;
  nativeBuildInputs = [ wrapGAppsHook4 gobject-introspection ];
  # pipewire for pipewiresrc, gst-plugins-rs for gtk4paintablesink.
  buildInputs = [ gtk4 gst_all_1.gstreamer gst_all_1.gst-plugins-base gst_all_1.gst-plugins-rs pipewire ];
  installPhase = ''
    mkdir -p $out/bin
    { echo "#!${python}/bin/python3"; tail -n +2 ${./n1x-mirror.py}; } > $out/bin/n1x-mirror
    chmod +x $out/bin/n1x-mirror
    install -Dm644 /dev/stdin $out/share/applications/n1x-mirror.desktop <<EOF
    [Desktop Entry]
    Type=Application
    Name=Mirror Display
    Comment=Show the built-in screen full-screen on the external monitor (Esc to close)
    Exec=n1x-mirror
    Icon=video-display
    Categories=Utility;
    EOF
  '';
  meta.mainProgram = "n1x-mirror";
}
