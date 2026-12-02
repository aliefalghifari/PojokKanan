import { ApiRequestError } from "./api";

/** Pesan login selalu generik; jangan pernah membocorkan apakah email terdaftar. */
export function loginErrorMessage(error: unknown): string {
  if (error instanceof ApiRequestError) {
    switch (error.status) {
      case 400:
        return "Email atau password tidak valid.";
      case 401:
        return "Email atau password salah.";
      case 429:
        return "Terlalu banyak percobaan. Tunggu beberapa menit lalu coba lagi.";
      case 503:
        return "Server sedang tidak tersedia. Coba lagi sebentar lagi.";
      default:
        break;
    }
  }

  return "Tidak bisa menghubungi server. Periksa koneksi lalu coba lagi.";
}

export function changePasswordErrorMessage(error: unknown): string {
  if (error instanceof ApiRequestError) {
    switch (error.status) {
      case 400:
        return error.message;
      case 401:
        return "Sesi sudah berakhir. Masuk lagi untuk melanjutkan.";
      case 403:
        return "Sesi ini tidak diizinkan mengganti password.";
      case 422:
        return error.message;
      case 429:
        return "Terlalu banyak percobaan. Tunggu beberapa menit lalu coba lagi.";
      case 503:
        return "Server sedang tidak tersedia. Coba lagi sebentar lagi.";
      default:
        break;
    }
  }

  return "Tidak bisa menghubungi server. Periksa koneksi lalu coba lagi.";
}
