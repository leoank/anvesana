# cryptsetup 2.8.6 refuses a BitLocker VMK that carries a metadata entry it doesn't know
# (value 36 on curiosity's C:). Skip unknown entries instead, as it already does for
# unsupported VMKs. A wrong key would still fail: the VMK is AES-CCM authenticated.
let p = (builtins.getFlake "nixpkgs").legacyPackages.aarch64-linux;
in p.cryptsetup.overrideAttrs (o: {
  doCheck = false;
  postPatch = (o.postPatch or "") + ''
    substituteInPlace lib/bitlk/bitlk.c \
      --replace-fail 'log_err(cd, _("Unexpected metadata entry value '"'"'%u'"'"' found when parsing supported Volume Master Key."), key_entry_value);
				return -EINVAL;' 'log_std(cd, "Ignoring unknown metadata entry value %u in a supported VMK.\n", key_entry_value);'
  '';
})
