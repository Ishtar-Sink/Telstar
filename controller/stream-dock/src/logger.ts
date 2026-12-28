import { appendFileSync, mkdirSync, renameSync, statSync } from "node:fs";
import { dirname } from "node:path";

const MAX_LOG_BYTES = 256 * 1024;

export interface Logger {
  info(message: string): void;
  error(message: string): void;
}

export class FileLogger implements Logger {
  constructor(private readonly path: string) {}

  info(message: string): void {
    this.write("INFO", message);
  }

  error(message: string): void {
    this.write("ERROR", message);
  }

  private write(level: string, message: string): void {
    try {
      mkdirSync(dirname(this.path), { recursive: true });
      this.rotate();
      appendFileSync(this.path, `${new Date().toISOString()} ${level} ${message}\n`);
    } catch {
      // Sem registro o plugin ainda funciona; não há onde relatar esta falha.
    }
  }

  private rotate(): void {
    const size = statSync(this.path, { throwIfNoEntry: false })?.size ?? 0;
    if (size > MAX_LOG_BYTES) renameSync(this.path, `${this.path}.old`);
  }
}
