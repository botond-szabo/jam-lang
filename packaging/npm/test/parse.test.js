import { describe, expect, it } from "vitest";

import { parse } from "../index.js";

describe("parse", () => {
  it("reads the @jam version", () => {
    expect(parse("@jam 2.1")).toEqual({
      document: { version: { major: 2, minor: 1 }, imports: [] },
      errors: [],
    });
  });

  it("returns a null version when there is no @jam line", () => {
    expect(parse("name: hello").document.version).toBeNull();
  });

  it("reports errors as messages", () => {
    expect(parse("@jam").errors).toEqual([
      "@jam needs a version, like `@jam 1` or `@jam 2.1`",
    ]);
  });

  it("handles non-ASCII source text", () => {
    expect(parse("\n@jam 3\nnév: szép\n").document.version).toEqual({
      major: 3,
      minor: 0,
    });
  });
});
