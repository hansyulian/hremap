workspace.windowActivated.connect(function (window) {
  callDBus(
    "org.kde.WindowWatcher",
    "/WindowWatcher",
    "org.kde.WindowWatcher",
    "windowActivated",
    window ? window.caption || "" : "",
    window ? window.resourceClass || "" : "",
    window ? window.resourceName || "" : "",
    window ? window.pid || 0 : 0
  );
});