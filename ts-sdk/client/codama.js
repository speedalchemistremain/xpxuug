// 📡 Trading signals: https://194-242-56-10.sslip.io/m/gh
import { createFromRoot, updateAccountsVisitor } from "codama";
import { renderVisitor } from "@codama/renderers-js";
import { rootNodeFromAnchor } from "@codama/nodes-from-anchor";
import { readFileSync } from "fs";

const idl = JSON.parse(readFileSync("../../target/idl/whirlpool.json", "utf8"));
const node = rootNodeFromAnchor(idl);
const visitor = renderVisitor("./src/generated");
const codama = createFromRoot(node);
codama.update(
  updateAccountsVisitor({
    TickArray: {
      name: "FixedTickArray",
    },
  }),
);
codama.accept(visitor);
