<?php

// Prints Mobile Detect's rule arrays, at the version pinned in conformance/php/composer.lock, as JSON.
// `scripts/translate-rules.py` reads it and writes the Rust rule tables. Run from the repository root:
//
//   php scripts/dump-rules.php | python3 scripts/translate-rules.py > crates/oxblade-mobile-detect/src/rules.rs

declare(strict_types=1);

require __DIR__ . '/../conformance/php/vendor/autoload.php';

echo json_encode([
    'version' => Mobile_Detect::getScriptVersion(),
    'phone' => Mobile_Detect::getPhoneDevices(),
    'tablet' => Mobile_Detect::getTabletDevices(),
    'os' => Mobile_Detect::getOperatingSystems(),
    'browsers' => Mobile_Detect::getBrowsers(),
    'utilities' => Mobile_Detect::getUtilities(),
], JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES), "\n";
