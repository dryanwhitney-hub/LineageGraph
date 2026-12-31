import jsQR from 'jsqr';

/**
 * Deterministic QR target URL builder:
 * Static base URL + `#rel=` + Henry code so external tools can simply concatenate both parts.
 */
export function buildQrTargetUrl(baseUrl: string, henryCode: string): string {
  const cleanBase = (baseUrl || '').trim();
  const cleanCode = (henryCode || '').trim();
  if (!cleanBase) return `#rel=${encodeURIComponent(cleanCode)}`;
  if (cleanBase.includes('#rel=')) {
    return `${cleanBase}${encodeURIComponent(cleanCode)}`;
  }
  const normalized = cleanBase.endsWith('/') ? cleanBase : `${cleanBase}/`;
  return `${normalized}#rel=${encodeURIComponent(cleanCode)}`;
}

/**
 * Parses a Henry code from a scanned QR string or URL hash/query.
 * Supports:
 * - https://.../#rel=1.2.3
 * - #rel=1.2.3
 * - https://.../?rel=1.2.3
 * - LG:1.2.3 / LG:HENRY:1.2.3
 * - Bare Henry code (e.g. 1.2.3 or 1A.2)
 */
export function parseQrHenryCode(rawInput: string): string | null {
  const raw = (rawInput || '').trim();
  if (!raw) return null;

  const hashMatch = raw.match(/[#&?]rel=([^&#\s]+)/i);
  if (hashMatch && hashMatch[1]) {
    try {
      const decoded = decodeURIComponent(hashMatch[1]).trim();
      if (decoded) return decoded;
    } catch {
      return hashMatch[1].trim();
    }
  }

  const lgMatch = raw.match(/^LG:(?:HENRY:)?([^\s/#?&]+)$/i);
  if (lgMatch && lgMatch[1]) {
    return lgMatch[1].trim();
  }

  // Matches Henry codes (e.g. 1.2.3, 1A.2) and partner codes (e.g. 121-1, 1A.2-2)
  const cleaned = raw.replace(/\/+$/, '');
  if (/^[0-9A-Za-z]+(?:[.\-][0-9A-Za-z]+)*$/.test(cleaned) && cleaned.length <= 40) {
    return cleaned;
  }

  return null;
}

export function readDeepLinkHenryCode(): string | null {
  if (typeof window === 'undefined') return null;
  return parseQrHenryCode(window.location.hash || window.location.search || '');
}

/**
 * Removes `#rel=...` (or `?rel=...`) from the URL bar after handling a scan so a
 * browser reload does not re-open the last kinship card, while new camera scans
 * still fire `hashchange`.
 */
export function clearDeepLinkUrlHash(): void {
  if (typeof window === 'undefined' || typeof window.history?.replaceState !== 'function') {
    return;
  }
  try {
    const url = new URL(window.location.href);
    let changed = false;
    if (/(?:^|[#&])rel=/i.test(url.hash)) {
      url.hash = '';
      changed = true;
    }
    if (url.searchParams.has('rel')) {
      url.searchParams.delete('rel');
      changed = true;
    }
    if (changed) {
      window.history.replaceState(null, '', url.pathname + url.search + url.hash);
    }
  } catch {
    // ignore restricted history API environments
  }
}

interface NativeBarcodeDetector {
  detect(source: HTMLVideoElement | HTMLCanvasElement): Promise<Array<{ rawValue?: string }>>;
}

function createNativeQrDetector(): NativeBarcodeDetector | null {
  const win = window as unknown as {
    BarcodeDetector?: new (opts: { formats: string[] }) => NativeBarcodeDetector;
  };
  if (!win.BarcodeDetector) return null;
  try {
    return new win.BarcodeDetector({ formats: ['qr_code'] });
  } catch {
    return null;
  }
}

export async function startQrCameraScan(
  videoEl: HTMLVideoElement,
  onDetected: (henryCode: string, rawValue: string) => void
): Promise<() => void> {
  if (!navigator.mediaDevices || !navigator.mediaDevices.getUserMedia) {
    throw new Error('CAMERA_UNAVAILABLE');
  }

  const stream = await navigator.mediaDevices.getUserMedia({
    video: {
      facingMode: { ideal: 'environment' },
      width: { ideal: 1280 },
      height: { ideal: 720 },
    },
    audio: false,
  });

  videoEl.srcObject = stream;
  videoEl.setAttribute('playsinline', 'true');
  await videoEl.play();

  const nativeDetector = createNativeQrDetector();
  const canvas = document.createElement('canvas');
  const ctx = canvas.getContext('2d', { willReadFrequently: true });

  let stopped = false;
  let rafId = 0;
  let lastScanTs = 0;

  const stop = () => {
    stopped = true;
    if (rafId) cancelAnimationFrame(rafId);
    for (const track of stream.getTracks()) {
      track.stop();
    }
    videoEl.srcObject = null;
  };

  const tick = async (ts: number) => {
    if (stopped) return;
    if (ts - lastScanTs >= 180 && videoEl.readyState >= 2 && videoEl.videoWidth > 0) {
      lastScanTs = ts;
      try {
        let rawVal: string | null = null;
        if (nativeDetector) {
          const hits = await nativeDetector.detect(videoEl);
          if (hits.length > 0 && hits[0].rawValue) {
            rawVal = hits[0].rawValue;
          }
        } else if (ctx) {
          const w = Math.min(640, videoEl.videoWidth);
          const h = Math.round((videoEl.videoHeight / videoEl.videoWidth) * w);
          if (canvas.width !== w || canvas.height !== h) {
            canvas.width = w;
            canvas.height = h;
          }
          ctx.drawImage(videoEl, 0, 0, w, h);
          const imgData = ctx.getImageData(0, 0, w, h);
          const res = jsQR(imgData.data, w, h, { inversionAttempts: 'dontInvert' });
          if (res && res.data) {
            rawVal = res.data;
          }
        }

        if (rawVal) {
          const parsed = parseQrHenryCode(rawVal);
          if (parsed) {
            stop();
            onDetected(parsed, rawVal);
            return;
          }
        }
      } catch {
        // ignore single-frame decode errors
      }
    }
    rafId = requestAnimationFrame(tick);
  };

  rafId = requestAnimationFrame(tick);
  return stop;
}
