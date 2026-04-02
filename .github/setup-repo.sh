#!/bin/bash
# Run this once after creating the GitHub repo to set topics and description.
# Requires: gh cli (https://cli.github.com)

REPO="theleaks/UbiKeyZipper"

# Set repository description
gh repo edit "$REPO" \
  --description "Encrypt & compress folders with YubiKey hardware security — AES-256-GCM, touch-to-decrypt, cross-platform Rust GUI" \
  --homepage "https://github.com/$REPO"

# Set topics for GitHub SEO / discoverability
gh api -X PUT "repos/$REPO/topics" \
  -f "names[]=yubikey" \
  -f "names[]=encryption" \
  -f "names[]=aes-256-gcm" \
  -f "names[]=file-encryption" \
  -f "names[]=folder-encryption" \
  -f "names[]=hardware-security" \
  -f "names[]=piv" \
  -f "names[]=smart-card" \
  -f "names[]=rust" \
  -f "names[]=egui" \
  -f "names[]=compression" \
  -f "names[]=zstd" \
  -f "names[]=cross-platform" \
  -f "names[]=security" \
  -f "names[]=cryptography" \
  -f "names[]=desktop-app" \
  -f "names[]=fido2" \
  -f "names[]=rsa" \
  -f "names[]=zeroize" \
  -f "names[]=touch-to-decrypt"

echo "Done! Topics and description set."
echo "Next: Go to repo Settings > Social preview and upload a banner image."
