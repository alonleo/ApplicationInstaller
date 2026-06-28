import pngToIco from 'png-to-ico';
import { writeFileSync } from 'fs';
import { join, dirname } from 'path';
import { fileURLToPath } from 'url';

const __dirname = dirname(fileURLToPath(import.meta.url));
const root = join(__dirname, '..');

async function main() {
  // Use the 256x256 icon (or 512x512) as source
  const pngPath = join(root, 'src-tauri', 'icons', 'icon.png');
  const icoPath = join(root, 'src-tauri', 'icons', 'icon.ico');

  try {
    const buf = await pngToIco(pngPath);
    writeFileSync(icoPath, buf);
    console.log('Generated icon.ico successfully');
  } catch (e) {
    // Fallback: try the 512x512
    try {
      const pngPath2 = join(root, 'src-tauri', 'icons', '512x512.png');
      const buf = await pngToIco(pngPath2);
      writeFileSync(icoPath, buf);
      console.log('Generated icon.ico from 512x512.png successfully');
    } catch (e2) {
      console.error('Failed to generate icon.ico:', e2);
      process.exit(1);
    }
  }
}

main();
