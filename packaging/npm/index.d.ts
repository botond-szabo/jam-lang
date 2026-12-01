export interface JamVersion {
  major: number;
  minor: number;
}

export type ImportSource = "action" | "orb" | "docker";

export interface Import {
  source: ImportSource | null;
  namespace: string;
  name: string;
  version: string;
  alias: string | null;
}

export interface Document {
  version: JamVersion | null;
  imports: Import[];
}

export interface ParseOutput {
  document: Document;
  errors: string[];
}

export function parse(source: string): ParseOutput;
