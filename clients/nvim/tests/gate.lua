-- The markdown gate matrix (ADR-0088): every fence edge case the
-- server projection tests cover (crates/lsp/tests/markdown.rs),
-- asserted against M.has_epher_fence in a real markdown buffer.
-- Runner: clients/nvim/tests/run (nvim --headless -l).
local plugin_dir = vim.env.EPH_PLUGIN_DIR
if not plugin_dir then
  print("FAIL: run this suite through clients/nvim/tests/run")
  os.exit(1)
end
vim.opt.runtimepath:append(plugin_dir)

local ok, epher = pcall(require, "epher")
if not ok then
  print("FAIL require epher: " .. tostring(epher))
  os.exit(1)
end

local gate = epher.has_epher_fence
if type(gate) ~= "function" then
  print("FAIL epher.has_epher_fence is not exposed for tests")
  os.exit(1)
end

local failures = 0
local function check(name, expect, lines)
  local buf = vim.api.nvim_create_buf(false, true)
  vim.api.nvim_buf_set_name(buf, "case.md")
  vim.bo[buf].filetype = "markdown"
  vim.api.nvim_buf_set_lines(buf, 0, -1, false, lines)
  local got = gate(buf)
  if got == expect then
    print("PASS " .. name)
  else
    failures = failures + 1
    print("FAIL " .. name .. ": expected " .. tostring(expect) .. ", got " .. tostring(got))
  end
  vim.api.nvim_buf_delete(buf, { force = true })
end

-- Positive: one epher fence with content is enough.
check("simple fence", true, { "text", "```epher", "1 + 1", "```", "text" })
check("tilde fence", true, { "~~~epher", "1 + 1", "~~~" })
check("case+attrs", true, { "```EPHER lang=inline", "1", "```" })
check("no close runs to eof", true, { "```epher", "1 + 1" })
check("indent 3 spaces", true, { "   ```epher", "1", "   ```" })
check("long open short close", true, { "`````epher", "1", "```" })
check("short close is content", true, { "```epher", "1", "``", "2", "```" })

-- Negative: prose, other languages, structural rules.
check("prose only", false, { "# Title", "plain prose" })
check("other language", false, { "```python", "1 + 1", "```" })
check("empty fence", false, { "```epher", "```" })
check("indent 4 spaces", false, { "    ```epher", "1", "    ```" })
check("backtick in info", false, { "```epher `x`", "1", "```" })
check("nested in python", false, { "```python", "```epher", "1", "```", "```" })

print("")
print(string.format("gate: %d failure(s)", failures))
os.exit(failures == 0 and 0 or 1)
