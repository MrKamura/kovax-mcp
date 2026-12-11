declare module "@modelcontextprotocol/sdk/client/stdio.js" {
  import { Transport } from "@modelcontextprotocol/sdk/shared/transport.js";

  export class StdioClientTransport implements Transport {
    constructor(options: {
      command: string;
      args?: string[];
      env?: Record<string, string>;
      stderr?: "inherit" | "pipe" | "ignore";
    });
    start(): Promise<void>;
    close(): Promise<void>;
    send(message: unknown): Promise<void>;
    onmessage: ((message: unknown) => void) | null;
    onclose: (() => void) | null;
    onerror: ((error: Error) => void) | null;
    sessionId?(): string | undefined;
  }
}