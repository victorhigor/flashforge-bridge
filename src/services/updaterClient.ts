import { Channel, invoke } from "@tauri-apps/api/core";
import { check, type DownloadEvent, type Update } from "@tauri-apps/plugin-updater";
import { relaunch } from "@tauri-apps/plugin-process";
import { openUrl } from "@tauri-apps/plugin-opener";

export const GITHUB_REPO_URL = "https://github.com/zamora322/flashforge-bridge";
export const GITHUB_ISSUES_URL =
  "https://github.com/zamora322/flashforge-bridge/issues";
export const RELEASES_LATEST_URL =
  "https://github.com/zamora322/flashforge-bridge/releases/latest";

export interface UpdateProgressInfo {
  phase: "downloading" | "installing";
  downloadedBytes: number;
  totalBytes?: number;
  progressPercent?: number;
}

export type UpdateInstallOutcome = "installed" | "cancelled";

export async function checkForUpdate(): Promise<Update | null> {
  return check();
}

function createProgressHandler(
  onProgress: (info: UpdateProgressInfo) => void
): (event: DownloadEvent) => void {
  let downloadedBytes = 0;
  let totalBytes: number | undefined;

  return (event: DownloadEvent) => {
    switch (event.event) {
      case "Started":
        totalBytes = event.data.contentLength;
        onProgress({
          phase: "downloading",
          downloadedBytes: 0,
          totalBytes,
          progressPercent: totalBytes ? 0 : undefined,
        });
        break;
      case "Progress":
        downloadedBytes += event.data.chunkLength;
        onProgress({
          phase: "downloading",
          downloadedBytes,
          totalBytes,
          progressPercent:
            totalBytes && totalBytes > 0
              ? Math.min(100, Math.round((downloadedBytes / totalBytes) * 100))
              : undefined,
        });
        break;
      case "Finished":
        onProgress({
          phase: "installing",
          downloadedBytes,
          totalBytes,
          progressPercent: 100,
        });
        break;
    }
  };
}

export async function installUpdate(
  update: Update,
  onProgress: (info: UpdateProgressInfo) => void
): Promise<UpdateInstallOutcome> {
  let linuxPkgKind: string | null = null;
  try {
    linuxPkgKind = await invoke<string | null>(
      "get_linux_package_installer_kind"
    );
  } catch {
    linuxPkgKind = null;
  }

  const handleEvent = createProgressHandler(onProgress);

  if (linuxPkgKind === "rpm" || linuxPkgKind === "deb") {
    const onEvent = new Channel<DownloadEvent>();
    onEvent.onmessage = handleEvent;
    const outcome = await invoke<UpdateInstallOutcome>(
      "install_linux_package_update",
      { onEvent }
    );
    if (outcome === "cancelled") {
      return "cancelled";
    }
    await relaunch();
    return "installed";
  }

  await update.downloadAndInstall(handleEvent);
  await relaunch();
  return "installed";
}

export async function openExternalUrl(url: string): Promise<void> {
  await openUrl(url);
}

export async function openReleasesPage(): Promise<void> {
  await openUrl(RELEASES_LATEST_URL);
}
