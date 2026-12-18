# What we found in C:\Users\maste\AppData\Local\Programs\t3code\T3 Code (Beta).exe

T3 Code (Beta).exe is a program for Windows, built for x86_64 (64-bit). Its internal names were removed (stripped), so most functions will have generated names.

Evidence ev_637ba6037cc77d42d6e7550681a767431248dcf3957ed3018a41df185e24425f.

```json
{
  "architecture": "x86_64",
  "bits": 64,
  "dotnet_arch": null,
  "entry_point": "0x143030400",
  "format": "pe",
  "format_name": "PE (Windows)",
  "kind": "executable",
  "libraries": [
    "CRYPT32.dll",
    "DWrite.dll",
    "KERNEL32.dll",
    "VERSION.dll",
    "WINMM.dll",
    "WS2_32.dll",
    "ntdll.dll",
    "ffmpeg.dll",
    "COMCTL32.dll",
    "UIAutomationCore.DLL",
    "WTSAPI32.dll",
    "ADVAPI32.dll",
    "dbghelp.dll",
    "GDI32.dll",
    "OLEAUT32.dll",
    "SHELL32.dll",
    "SHLWAPI.dll",
    "USER32.dll",
    "ole32.dll",
    "CRYPTUI.dll",
    "dwmapi.dll",
    "api-ms-win-core-winrt-string-l1-1-0.dll",
    "api-ms-win-core-handle-l1-1-0.dll",
    "IPHLPAPI.DLL",
    "api-ms-win-core-winrt-l1-1-0.dll",
    "SETUPAPI.dll",
    "RPCRT4.dll",
    "pdh.dll",
    "PROPSYS.dll",
    "d3d11.dll",
    "dxgi.dll",
    "MMDevAPI.DLL"
  ],
  "next_steps": [
    {
      "tool": "core_overview_show",
      "why": "a one-page summary: sections, imports, counts"
    },
    {
      "tool": "native_functions_list",
      "why": "every function we found"
    },
    {
      "tool": "native_strings_find",
      "why": "find text the program shows or uses"
    },
    {
      "tool": "native_function_study",
      "why": "a full dossier on one function (start with main or the entry point)"
    },
    {
      "tool": "core_feature_find",
      "why": "follow a word you see in the app to the code behind it"
    },
    {
      "tool": "native_pe_resources_list",
      "why": "icons, version information and the manifest"
    }
  ],
  "operating_system": "Windows",
  "plain_english": "T3 Code (Beta).exe is a program for Windows, built for x86_64 (64-bit). Its internal names were removed (stripped), so most functions will have generated names.",
  "recommended_toolsets": [
    "core",
    "native",
    "formats"
  ],
  "stripped": true,
  "symbol_table_stripped": true,
  "toolchain_hints": []
}
```

## JavaScript application

Electron app app.asar 0.1.16: 16 source files, 171 IPC channel(s) (18 paired), 4 window(s), 4 endpoint(s), 10 route(s), bundled with esbuild/tsc.

Evidence ev_160017704113a1d9dce0313cc3f4456a33246a215b37b99621086cc2fc0ee36a.

```json
{
  "api_operations": [],
  "app_kind": "electron",
  "bundlers": [
    "esbuild",
    "tsc"
  ],
  "edges": [
    {
      "from": "api:__clerk_internal_electron",
      "kind": "has-member",
      "to": "member:__clerk_internal_electron.oauthTransport"
    },
    {
      "from": "api:__clerk_internal_electron",
      "kind": "has-member",
      "to": "member:__clerk_internal_electron.tokenCache"
    },
    {
      "from": "api:__clerk_internal_electron_passkeys",
      "kind": "has-member",
      "to": "member:__clerk_internal_electron_passkeys.capabilities"
    },
    {
      "from": "api:__clerk_internal_electron_passkeys",
      "kind": "has-member",
      "to": "member:__clerk_internal_electron_passkeys.create"
    },
    {
      "from": "api:__clerk_internal_electron_passkeys",
      "kind": "has-member",
      "to": "member:__clerk_internal_electron_passkeys.electronMajor"
    },
    {
      "from": "api:__clerk_internal_electron_passkeys",
      "kind": "has-member",
      "to": "member:__clerk_internal_electron_passkeys.get"
    },
    {
      "from": "api:__clerk_internal_electron_passkeys",
      "kind": "has-member",
      "to": "member:__clerk_internal_electron_passkeys.platform"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.acknowledgeSnapShot"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.allowThreadPopout"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.appActivation"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.appleSpeech"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.applySnapShotConfig"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.bootstrapSshBearerSession"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.cancelProviderAuthCallback"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.checkForUpdate"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.checkSnapShotShortcut"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.checkSystemPermission"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.chooseCustomFrontend"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.cliCommand"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.connectConfig"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.disconnectSshEnvironment"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.discoverSshHosts"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.dismissSnapShotAnimation"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.downloadUpdate"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.ensureSshEnvironment"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.fetchSshEnvironmentDescriptor"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.fetchSshSessionState"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.getAdvertisedEndpoints"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.getAppBranding"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.getClientPlatform"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.getClientSettings"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.getConnectionCatalog"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.getDatabaseMigrationProgress"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.getHostEnvironmentId"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.getLocalEnvironmentBearerToken"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.getLocalEnvironmentBootstraps"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.getLocalEnvironmentEnabled"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.getPathForFile"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.getPreferredSystemLanguages"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.getPrimaryPasteEnabled"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.getRelayTelemetryEnabled"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.getServerExposureState"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.getSnapShotState"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.getSystemLocale"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.getUpdateState"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.getWindowFullscreenState"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.getWindowZoomFactor"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.getWslState"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.installUpdate"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.isCustomFrontend"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.listPendingSnapShots"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.onMenuAction"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.onNotificationBadgeClear"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.onQuitShortcut"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.onSnapShotEvent"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.onSshPasswordPrompt"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.onSshPasswordPromptSettled"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.onTrackpadScrollBegin"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.onTrackpadScrollEnd"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.onUpdateState"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.onWindowFullscreenStateChange"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.openExternal"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.openSystemSettings"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.pasteAsText"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.pickFolder"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.pickProjectFavicon"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.pickThemeFiles"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.preview"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.previewSnapShotConfig"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.probeRemoteEditors"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.readMedia"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.readSnapShot"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.receiveProviderAuthCallback"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.releaseSshTunnelClaim"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.requestSnapShotPermissions"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.resolveSshHost"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.resolveSshPasswordPrompt"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.restartAudioService"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.restoreBundledFrontend"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.revealThreadPopout"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.revealWindow"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.setClientSettings"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.setConnectionCatalog"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.setLocalEnvironmentEnabled"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.setNotificationBadge"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.setServerExposureMode"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.setSnapShotAnimationDestination"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.setSnapShotShortcutSuppressed"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.setTailscaleServeEnabled"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.setTheme"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.setUpdateChannel"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.setWslBackendEnabled"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.setWslDistro"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.setWslOnly"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.setupSnapShot"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.showContextMenu"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.startFileDrag"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.toLocalBackendPath"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.webLinks"
    },
    {
      "from": "api:desktopBridge",
      "kind": "has-member",
      "to": "member:desktopBridge.writeClipboardPng"
    },
    {
      "from": "api:previewPictureInPicture",
      "kind": "has-member",
      "to": "member:previewPictureInPicture.onFrame"
    },
    {
      "from": "event:apps/desktop/dist-electron/backend/DesktopBackendRecoveryWorker.cjs#process:disconnect",
      "kind": "handled-by",
      "to": "fn:apps/desktop/dist-electron/backend/DesktopBackendRecoveryWorker.cjs#process.once(disconnect)@389"
    },
    {
      "from": "event:apps/desktop/dist-electron/electron/WindowsForegroundFocusWorker.cjs#parentPort:message",
      "kind": "handled-by",
      "to": "fn:apps/desktop/dist-electron/electron/WindowsForegroundFocusWorker.cjs#parentPort.on(message)@48"
    },
    {
      "from": "event:apps/desktop/dist-electron/mac-permission-preload.cjs#document.getElementById(app):click",
      "kind": "handled-by",
      "to": "fn:apps/desktop/dist-electron/mac-permission-preload.cjs#document.getElementById(app).addEventListener(click)@11"
    },
    {
      "from": "event:apps/desktop/dist-electron/mac-permission-preload.cjs#document.getElementById(app):dragstart",
      "kind": "handled-by",
      "to": "fn:apps/desktop/dist-electron/mac-permission-preload.cjs#document.getElementById(app).addEventListener(dragstart)@7"
    },
    {
      "from": "event:apps/desktop/dist-electron/mac-permission-preload.cjs#document.getElementById(close):click",
      "kind": "handled-by",
      "to": "fn:apps/desktop/dist-electron/mac-permission-preload.cjs#document.getElementById(close).addEventListener(click)@12"
    },
    {
      "from": "event:apps/desktop/dist-electron/mac-permission-preload.cjs#document:keydown",
      "kind": "handled-by",
      "to": "fn:apps/desktop/dist-electron/mac-permission-preload.cjs#document.addEventListener(keydown)@13"
    },
    {
      "from": "event:apps/desktop/dist-electron/mac-permission-preload.cjs#window:DOMContentLoaded",
      "kind": "handled-by",
      "to": "fn:apps/desktop/dist-electron/mac-permission-preload.cjs#window.addEventListener(DOMContentLoaded)@5"
    },
    {
      "from": "event:apps/desktop/dist-electron/main.cjs#abort.signal:abort",
      "kind": "handled-by",
      "to": "fn:apps/desktop/dist-electron/main.cjs#cancelled@124072"
    },
    {
      "from": "event:apps/desktop/dist-electron/main.cjs#app:before-quit",
      "kind": "handled-by",
      "to": "fn:apps/desktop/dist-electron/main.cjs#clear@38244"
    },
    {
      "from": "event:apps/desktop/dist-electron/main.cjs#app:browser-window-focus",
      "kind": "handled-by",
      "to": "fn:apps/desktop/dist-electron/main.cjs#clear@38244"
    },
    {
      "from": "event:apps/desktop/dist-electron/main.cjs#app:child-process-gone",
      "kind": "handled-by",
      "to": "fn:apps/desktop/dist-electron/main.cjs#onGone@125411"
    },
    {
      "from": "event:apps/desktop/dist-electron/main.cjs#app:open-url",
      "kind": "handled-by",
      "to": "fn:apps/desktop/dist-electron/main.cjs#openUrlListener@114307"
    },
    {
      "from": "event:apps/desktop/dist-electron/main.cjs#app:second-instance",
      "kind": "handled-by",
      "to": "fn:apps/desktop/dist-electron/main.cjs#secondInstanceListener@114312"
    },
    {
      "from": "event:apps/desktop/dist-electron/main.cjs#autoUpdater:before-quit-for-update",
      "kind": "handled-by",
      "to": "fn:apps/desktop/dist-electron/main.cjs#listener@155980"
    },
    {
      "from": "event:apps/desktop/dist-electron/main.cjs#body.on(data).on(end).on(error):close",
      "kind": "handled-by",
      "to": "fn:apps/desktop/dist-electron/main.cjs#onClose@24372"
    },
    {
      "from": "event:apps/desktop/dist-electron/main.cjs#body.on(data).on(end):error",
      "kind": "handled-by",
      "to": "fn:apps/desktop/dist-electron/main.cjs#onFinished@66196"
    },
    {
      "from": "event:apps/desktop/dist-electron/main.cjs#body.on(data).on(error).on(end):close",
      "kind": "handled-by",
      "to": "fn:apps/desktop/dist-electron/main.cjs#body.on(data).on(error).on(end).on(close)@71198"
    },
    {
      "from": "event:apps/desktop/dist-electron/main.cjs#body.on(data).on(error):end",
      "kind": "handled-by",
      "to": "fn:apps/desktop/dist-electron/main.cjs#body.on(data).on(error).on(end)@71195"
    },
    {
      "from": "event:apps/desktop/dist-electron/main.cjs#body.on(data):end",
      "kind": "handled-by",
      "to": "fn:apps/desktop/dist-electron/main.cjs#onFinished@66196"
    },
    {
      "from": "event:apps/desktop/dist-electron/main.cjs#body.on(data):error",
      "kind": "handled-by",
      "to": "fn:apps/desktop/dist-electron/main.cjs#body.on(data).on(error)@71192"
    },
    {
      "from": "event:apps/desktop/dist-electron/main.cjs#body:data",
      "kind": "handled-by",
      "to": "fn:apps/desktop/dist-electron/main.cjs#body.on(data)@57836"
    },
    {
      "from": "event:apps/desktop/dist-electron/main.cjs#body:data",
      "kind": "handled-by",
      "to": "fn:apps/desktop/dist-electron/main.cjs#onData@66165"
    },
    {
      "from": "event:apps/desktop/dist-electron/main.cjs#body:error",
      "kind": "handled-by",
      "to": "fn:apps/desktop/dist-electron/main.cjs#body.on(error)@84365"
    },
    {
      "from": "event:apps/desktop/dist-electron/main.cjs#body:error",
      "kind": "handled-by",
      "to": "fn:apps/desktop/dist-electron/main.cjs#noop@57829"
    },
    {
      "from": "event:apps/desktop/dist-electron/main.cjs#bus:error",
      "kind": "handled-by",
      "to": "fn:apps/desktop/dist-electron/main.cjs#bus.on(error)@158462"
    },
    {
      "from": "event:apps/desktop/dist-electron/main.cjs#bus:error",
      "kind": "handled-by",
      "to": "fn:apps/desktop/dist-electron/main.cjs#ignore@99727"
    },
    {
      "from": "event:apps/desktop/dist-electron/main.cjs#bus:message",
      "kind": "handled-by",
      "to": "fn:apps/desktop/dist-electron/main.cjs#onMessage@24356"
    },
    {
      "from": "event:apps/desktop/dist-electron/main.cjs#cachedValue.body.on(data).on(end):error",
      "kind": "handled-by",
      "to": "fn:apps/desktop/dist-electron/main.cjs#cachedValue.body.on(data).on(end).on(error)@75333"
    },
    {
      "from": "event:apps/desktop/dist-electron/main.cjs#cachedValue.body.on(data):end",
      "kind": "handled-by",
      "to": "fn:apps/desktop/dist-electron/main.cjs#cachedValue.body.on(data).on(end)@75330"
    },
    {
      "from": "event:apps/desktop/dist-electron/main.cjs#cachedValue.body:data",
      "kind": "handled-by",
      "to": "fn:apps/desktop/dist-electron/main.cjs#cachedValue.body.on(data)@75322"
    },
    {
      "from": "event:apps/desktop/dist-electron/main.cjs#childProcess.stderr:error",
    
```
