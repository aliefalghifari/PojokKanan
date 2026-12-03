import { ApiRequestError } from "./api";

export function adminErrorMessage(error: unknown): string {
  if (error instanceof ApiRequestError) {
    switch (error.status) {
      case 400:
        return error.message || "Data yang dikirim tidak valid.";
      case 401:
        return "Sesi sudah berakhir. Masuk lagi untuk melanjutkan.";
      case 403:
        return "Akun ini tidak punya akses admin.";
      case 404:
        return "Akun tidak ditemukan. Muat ulang halaman.";
      case 409:
        return "Email itu sudah dipakai akun lain.";
      case 422:
        return error.message;
      case 503:
        return "Server sedang tidak tersedia. Coba lagi sebentar lagi.";
      default:
        break;
    }
  }

  return "Tidak bisa menghubungi server. Periksa koneksi lalu coba lagi.";
}

export const auditActionLabels: Record<string, string> = {
  "user.create": "Membuat akun",
  "user.role_change": "Mengubah peran",
  "user.password_reset": "Reset password",
  "user.disable": "Menonaktifkan akun",
  "user.enable": "Mengaktifkan akun",
  "user.password_change": "Mengganti password",
};

export function auditActionLabel(action: string): string {
  return auditActionLabels[action] ?? action;
}
