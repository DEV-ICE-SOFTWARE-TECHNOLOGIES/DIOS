#!/usr/bin/env python3
# SPDX-FileCopyrightText: DEV-ICE-SOFTWARE-TECHNOLOGIES / DIOS Project
# SPDX-License-Identifier: Apache-2.0
"""Unit tests for scripts/extract-pixel-vendor.py and pixel-port-manifest.toml."""

import gzip
import importlib.util
import json
import pathlib
import sys
import tempfile
import unittest
import zipfile

SCRIPTS_DIR = pathlib.Path(__file__).resolve().parent
SPEC = importlib.util.spec_from_file_location(
    "extract_pixel_vendor", SCRIPTS_DIR / "extract-pixel-vendor.py"
)
assert SPEC and SPEC.loader
MOD = importlib.util.module_from_spec(SPEC)
sys.modules["extract_pixel_vendor"] = MOD
SPEC.loader.exec_module(MOD)


def _write_dummy_zip(path: pathlib.Path, member: str = "classes.dex", data: bytes = b"dex") -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    with zipfile.ZipFile(path, "w") as z:
        z.writestr(member, data)


class TestPixelPortManifest(unittest.TestCase):
    def setUp(self) -> None:
        self.manifest_path = SCRIPTS_DIR / "pixel-port-manifest.toml"
        self.manifest = MOD.load_manifest(self.manifest_path)

    def test_manifest_valid_and_collision_free(self) -> None:
        MOD.validate_manifest(self.manifest)

    def test_blocklist_rejects_forbidden_components(self) -> None:
        forbidden = [
            "SystemUIGoogle",
            "SettingsGoogle",
            "framework-res__cheetah__auto_generated_rro_product",
            "framework-res__nosdcard__auto_generated_characteristics_rro",
            "UdfpsOverlay",
            "TrafficLightFaceOverlay",
            "WifiOverlay2022_C10",
            "PixelNfc",
            "com.google.edgetpu_app_service-V3-ndk.so",
            "libedgetpu.so",
            "DarwiNN",
            "ShannonIms",
            "ShannonRcs",
            "grilservice",
            "OemRilService",
            "SSRestartDetector",
            "ConnectivityThermalPowerManager",
            "HbmSVManager",
            "HotwordEnrollmentOKGoogleFUSIONPro",
            "HotwordEnrollmentXGoogleFUSIONPro",
            "GoogleCamera",
            "PixelCameraServices",
            "Chrome-Stub",
            "WebViewGoogle-Stub",
            "TrichromeLibrary-Stub",
            "vendor/lib64/foo.so",
            "odm/etc/bar.xml",
        ]
        for item in forbidden:
            with self.subTest(item=item):
                self.assertIsNotNone(MOD.check_blocklist(item, self.manifest))

    def test_optional_region_skip_is_soft_not_hard_blocklist(self) -> None:
        soft = [
            "VZWAPNLib",
            "MyVerizonServices",
            "vzw_mvs_permissions.xml",
            "felica",
            "RetailCorePrebuilt",
            "FactoryOtaPrebuilt",
        ]
        for item in soft:
            with self.subTest(item=item):
                self.assertIsNone(MOD.check_blocklist(item, self.manifest))
                self.assertIsNotNone(MOD.check_optional_region_skip(item, self.manifest))

    def test_portable_pixel_packages_not_blocked(self) -> None:
        allowed = [
            "Flipendo",
            "Tycho",
            "GCS",
            "SCONE",
            "DreamlinerPrebuilt",
            "BetterBugStub",
            "PixelSupportPrebuilt",
            "CarrierSettings",
            "CarrierWifi",
            "CarrierSetup",
            "CarrierLocation",
            "CarrierMetrics",
            "WfcActivation",
            "ImsServiceEntitlement",
            "TetheringEntitlement",
            "CbrsNetworkMonitor",
            "EuiccGoogle",
            "SystemUIGXOverlay",
            "PixelConnectivityOverlay2022",
            "PixelTetheringOverlay2021",
            "PixelBatteryHealthOverlay",
            "TelecomOverlayDeprecatedGoogle",
            "UwbVendorService",
        ]
        for item in allowed:
            with self.subTest(item=item):
                self.assertIsNone(MOD.check_blocklist(item, self.manifest))

    def test_no_privapp_log_in_safe_props(self) -> None:
        props = self.manifest.get("safe_props", {})
        self.assertNotIn("ro.control_privapp_permissions", props)


class TestExtractPixelVendor(unittest.TestCase):
    def test_synthetic_extraction_generates_valid_soong_tree(self) -> None:
        with tempfile.TemporaryDirectory() as td:
            root = pathlib.Path(td)
            ext = root / "extracted"
            out = root / "out"

            # Populate synthetic product/system_ext/system tree
            _write_dummy_zip(ext / "product/priv-app/Phonesky/Phonesky.apk")
            _write_dummy_zip(ext / "product/priv-app/AICorePrebuilt-2026/AICorePrebuilt-2026.apk")
            _write_dummy_zip(ext / "product/app/LatinIMEGooglePrebuilt/LatinIMEGooglePrebuilt.apk")
            _write_dummy_zip(ext / "system_ext/priv-app/NexusLauncherRelease/NexusLauncherRelease.apk")
            _write_dummy_zip(ext / "system/priv-app/DocumentsUIGoogle/DocumentsUIGoogle.apk")

            # Gunzipped Chrome.apk.gz
            raw_chrome = root / "Chrome.apk"
            _write_dummy_zip(raw_chrome)
            chrome_gz = ext / "product/app/Chrome/Chrome.apk.gz"
            chrome_gz.parent.mkdir(parents=True, exist_ok=True)
            with raw_chrome.open("rb") as fin, gzip.open(chrome_gz, "wb") as fout:
                fout.write(fin.read())

            # APEX
            _write_dummy_zip(
                ext / "product/apex/com.google.android.gmssystem.prodvic.apex",
                member="apex_manifest.pb",
                data=b"\x00",
            )

            # Chimera APK + forbidden oat/ file (oat must be skipped)
            _write_dummy_zip(
                ext / "product/priv-app/PrebuiltGmsCore/app_chimera/m/PrebuiltGmsCoreVic_AdsDynamite/PrebuiltGmsCoreVic_AdsDynamite.apk"
            )
            oat_file = ext / "product/priv-app/PrebuiltGmsCore/oat/arm64/foo.odex"
            oat_file.parent.mkdir(parents=True, exist_ok=True)
            oat_file.write_bytes(b"odex")

            # Forbidden Tensor & Verizon APKs (must NOT appear in output)
            _write_dummy_zip(ext / "product/priv-app/GoogleCamera/GoogleCamera.apk")
            _write_dummy_zip(ext / "system_ext/priv-app/SystemUIGoogle/SystemUIGoogle.apk")
            _write_dummy_zip(ext / "system_ext/priv-app/MyVerizonServices/MyVerizonServices.apk")

            # Framework JAR, overlay, fonts, audio, sysconfig, permissions
            _write_dummy_zip(ext / "product/framework/libhwinfo.jar")
            _write_dummy_zip(ext / "product/overlay/GoogleConfigOverlay.apk")
            font_p = ext / "product/fonts/GoogleSansFlex-Regular.ttf"
            font_p.parent.mkdir(parents=True, exist_ok=True)
            font_p.write_bytes(b"TTF")
            fc_p = ext / "product/etc/fonts_customization.xml"
            fc_p.parent.mkdir(parents=True, exist_ok=True)
            fc_p.write_text("<fonts-modification version=\"1\"/>\n", encoding="utf-8")
            sc_p = ext / "product/etc/sysconfig/nexus.xml"
            sc_p.parent.mkdir(parents=True, exist_ok=True)
            sc_p.write_text("<config><feature name=\"com.google.android.feature.PIXEL_EXPERIENCE\"/></config>\n", encoding="utf-8")

            report = MOD.run_extraction(
                manifest_path=SCRIPTS_DIR / "pixel-port-manifest.toml",
                out_dir=out,
                extracted_dir=ext,
            )

            self.assertEqual(report["blocklist_hits"], 0)
            self.assertTrue((out / "Android.bp").is_file())
            self.assertTrue((out / "aura-gapps.mk").is_file())
            self.assertTrue((out / "profiles/dios_snapdragon.mk").is_file())
            self.assertTrue((out / "profiles/core.mk").is_file())
            self.assertTrue((out / "EXTRACTION_REPORT.json").is_file())

            # Gunzipped Chrome APK starts with ZIP magic
            chrome_out = out / "proprietary/product/app/Chrome/Chrome.apk"
            self.assertTrue(chrome_out.is_file())
            self.assertEqual(chrome_out.read_bytes()[:4], b"PK\x03\x04")

            bp = (out / "Android.bp").read_text(encoding="utf-8")
            self.assertIn('name: "NexusLauncherRelease"', bp)
            self.assertIn('overrides: ["Launcher3", "Launcher3QuickStep"]', bp)
            self.assertIn("system_ext_specific: true,", bp)
            self.assertIn('name: "Phonesky"', bp)
            self.assertIn("product_specific: true,", bp)
            self.assertIn('name: "DocumentsUIGoogle"', bp)
            self.assertIn("install_path_skip_module_dir: true,", bp)
            self.assertIn('name: "aura_gms_mod_PrebuiltGmsCoreVic_AdsDynamite"', bp)
            self.assertIn("prebuilt_overlay {", bp)
            self.assertIn('name: "libhwinfo"', bp)
            self.assertNotIn("GoogleCamera", bp)
            self.assertNotIn("SystemUIGoogle", bp)
            self.assertNotIn("MyVerizonServices", bp)
            self.assertFalse((out / "proprietary/product/priv-app/PrebuiltGmsCore/oat").exists())

            mk = (out / "aura-gapps.mk").read_text(encoding="utf-8")
            self.assertNotIn("privapp_permissions=log", mk)
            self.assertIn("com.google.android.gmssystem.prodvic.apex", mk)

            # Verify JSON report is valid
            loaded = json.loads((out / "EXTRACTION_REPORT.json").read_text(encoding="utf-8"))
            self.assertEqual(loaded["blocklist_hits"], 0)
            self.assertEqual(loaded["counts"]["apex"], 1)


if __name__ == "__main__":
    unittest.main()
