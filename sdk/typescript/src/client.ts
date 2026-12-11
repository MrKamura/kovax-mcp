import { Client } from "@modelcontextprotocol/sdk/client/index.js";
import { StdioClientTransport } from "@modelcontextprotocol/sdk/client/stdio.js";

export interface KovaxClientOptions {
  /** Path to kovax-mcp binary. Default: "kovax-mcp" (must be in PATH) */
  binaryPath?: string;
  /** Backend to use: "stub" or "cdp". Default: "cdp" */
  backend?: "stub" | "cdp";
  /** Additional environment variables */
  env?: Record<string, string>;
}

export interface SessionInfo {
  id: string;
  label?: string;
  tab_count: number;
  active_tab?: string;
}

export interface NavigateResult {
  session_id: string;
  tab_id: string;
  url: string;
  title: string;
  status: number;
}

export interface TabInfo {
  id: string;
  url: string;
  title: string;
  active: boolean;
}

interface ToolResultContent {
  type: string;
  text?: string;
  data?: string;
  mimeType?: string;
}

interface ToolResult {
  content: ToolResultContent[];
  isError?: boolean;
}

/**
 * TypeScript client for Kovax MCP browser runtime.
 *
 * Spawns a kovax-mcp process and communicates via MCP stdio transport.
 *
 * @example
 * ```typescript
 * const kovax = new KovaxClient({ backend: "cdp" });
 * await kovax.start();
 *
 * const session = await kovax.sessionNew({ label: "my-task" });
 * await kovax.goto("https://example.com", { sessionId: session.id });
 * const snapshot = await kovax.snapshot({ sessionId: session.id });
 * console.log(snapshot);
 *
 * await kovax.stop();
 * ```
 */
export class KovaxClient {
  private client: Client | null = null;
  private transport: StdioClientTransport | null = null;
  private options: Required<KovaxClientOptions>;

  constructor(options: KovaxClientOptions = {}) {
    this.options = {
      binaryPath: options.binaryPath ?? "kovax-mcp",
      backend: options.backend ?? "cdp",
      env: options.env ?? {},
    };
  }

  /**
   * Start the kovax-mcp process and connect via MCP.
   */
  async start(): Promise<void> {
    const env: Record<string, string> = {
      ...(process.env as Record<string, string>),
      KOVAX_BACKEND: this.options.backend,
      ...this.options.env,
    };

    this.transport = new StdioClientTransport({
      command: this.options.binaryPath,
      env,
    });

    this.client = new Client(
      {
        name: "kovax-sdk",
        version: "0.1.0",
      },
      {
        capabilities: {},
      }
    );

    await this.client.connect(this.transport);
  }

  /**
   * Stop the kovax-mcp process.
   */
  async stop(): Promise<void> {
    if (this.client) {
      await this.client.close();
      this.client = null;
    }
    if (this.transport) {
      await this.transport.close();
      this.transport = null;
    }
  }

  /**
   * Create a new browsing session.
   */
  async sessionNew(params?: { label?: string }): Promise<SessionInfo> {
    const result = await this.callTool("session_new", params ?? {});
    return JSON.parse(this.text(result));
  }

  /**
   * List all active sessions.
   */
  async sessionList(): Promise<SessionInfo[]> {
    const result = await this.callTool("session_list", {});
    return JSON.parse(this.text(result));
  }

  /**
   * Close a session.
   */
  async sessionClose(sessionId: string): Promise<string> {
    const result = await this.callTool("session_close", { session_id: sessionId });
    return this.text(result);
  }

  /**
   * Navigate to a URL.
   */
  async goto(url: string, params?: { sessionId?: string }): Promise<NavigateResult> {
    const args: Record<string, unknown> = { url };
    if (params?.sessionId) {
      args.session_id = params.sessionId;
    }
    const result = await this.callTool("goto", args);
    return JSON.parse(this.text(result));
  }

  /**
   * Get accessibility snapshot.
   */
  async snapshot(params?: {
    sessionId?: string;
    format?: "a11y" | "markdown" | "both";
  }): Promise<string> {
    const args: Record<string, unknown> = {};
    if (params?.sessionId) {
      args.session_id = params.sessionId;
    }
    if (params?.format) {
      args.format = params.format;
    }
    const result = await this.callTool("snapshot", args);
    return this.text(result);
  }

  /**
   * Extract page as markdown.
   */
  async markdown(params?: { sessionId?: string }): Promise<string> {
    const args: Record<string, unknown> = {};
    if (params?.sessionId) {
      args.session_id = params.sessionId;
    }
    const result = await this.callTool("markdown", args);
    return this.text(result);
  }

  /**
   * Click an element by ref.
   */
  async click(refId: string, params?: { sessionId?: string }): Promise<string> {
    const args: Record<string, unknown> = { ref_id: refId };
    if (params?.sessionId) {
      args.session_id = params.sessionId;
    }
    const result = await this.callTool("click", args);
    return this.text(result);
  }

  /**
   * Fill a textbox by ref.
   */
  async fill(
    refId: string,
    text: string,
    params?: { sessionId?: string }
  ): Promise<string> {
    const args: Record<string, unknown> = { ref_id: refId, text };
    if (params?.sessionId) {
      args.session_id = params.sessionId;
    }
    const result = await this.callTool("fill", args);
    return this.text(result);
  }

  /**
   * List tabs in a session.
   */
  async tabs(params?: { sessionId?: string }): Promise<{ session_id: string; tabs: TabInfo[] }> {
    const args: Record<string, unknown> = {};
    if (params?.sessionId) {
      args.session_id = params.sessionId;
    }
    const result = await this.callTool("tabs", args);
    return JSON.parse(this.text(result));
  }

  /**
   * Focus a tab.
   */
  async tabFocus(tabId: string, params?: { sessionId?: string }): Promise<TabInfo> {
    const args: Record<string, unknown> = { tab_id: tabId };
    if (params?.sessionId) {
      args.session_id = params.sessionId;
    }
    const result = await this.callTool("tab_focus", args);
    return JSON.parse(this.text(result));
  }

  /**
   * Capture a screenshot. Returns PNG bytes.
   */
  async screenshot(params?: { sessionId?: string }): Promise<Buffer> {
    const args: Record<string, unknown> = {};
    if (params?.sessionId) {
      args.session_id = params.sessionId;
    }
    const result = await this.callTool("screenshot", args);
    const imageContent = result.content.find((c) => c.type === "image");
    if (!imageContent || !imageContent.data) {
      throw new Error("No image in screenshot response");
    }
    return Buffer.from(imageContent.data, "base64");
  }

  /**
   * Get server status.
   */
  async status(): Promise<Record<string, unknown>> {
    const result = await this.callTool("status", {});
    return JSON.parse(this.text(result));
  }

  private async callTool(name: string, args: Record<string, unknown>): Promise<ToolResult> {
    if (!this.client) {
      throw new Error("Not connected. Call start() first.");
    }
    const result = await this.client.callTool({ name, arguments: args });
    return result as unknown as ToolResult;
  }

  private text(result: ToolResult): string {
    const block = result.content.find((c) => c.type === "text");
    if (!block?.text) {
      throw new Error("No text content in response");
    }
    return block.text;
  }
}