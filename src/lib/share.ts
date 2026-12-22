import type { Customer } from '../data/db';
import type { Country } from './countries';

const isAbort = (e: unknown) => e instanceof DOMException && e.name === 'AbortError';

export function downloadFile(file: File) {
  const url = URL.createObjectURL(file);
  const link = document.createElement('a');
  link.href = url;
  link.download = file.name;
  link.click();
  setTimeout(() => URL.revokeObjectURL(url), 60_000);
}

export const canShareFile = (file: File) => navigator.canShare?.({ files: [file] }) ?? false;

/** Abre el menú «Compartir» del celular. Devuelve false si el usuario lo cerró. */
export async function shareFile(file: File): Promise<boolean> {
  try {
    await navigator.share({ files: [file] });
    return true;
  } catch (e) {
    if (isAbort(e)) return false;
    downloadFile(file);
    return true;
  }
}

export async function shareText(text: string) {
  if (navigator.share) {
    try {
      await navigator.share({ text });
      return;
    } catch (e) {
      if (isAbort(e)) return;
    }
  }
  window.open(`https://wa.me/?text=${encodeURIComponent(text)}`, '_blank', 'noopener');
}

/** Chat de WhatsApp con el cliente; sin teléfono, WhatsApp deja elegir el contacto. */
export function whatsappLink(customer: Customer, text: string, country: Country): string {
  let phone = customer.phone.replace(/^0+/, '');
  if (phone && !(phone.startsWith(country.dial) && phone.length > 10)) phone = country.dial + phone;
  return `https://wa.me/${phone}?text=${encodeURIComponent(text)}`;
}
