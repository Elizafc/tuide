-- [[ Basic Keymaps ]]
-- Open Oil
vim.keymap.set("n", "<leader>o", vim.cmd.Oil, { desc = "Open file explorer (Oil)" })

-- Better movement in wrapped text
vim.keymap.set(
	"n",
	"j",
	'v:count == 0 ? "gj" : "j"',
	{ expr = true, silent = true, desc = "Move down by display line (respect wrapping)" }
)
vim.keymap.set(
	"n",
	"k",
	'v:count == 0 ? "gk" : "k"',
	{ expr = true, silent = true, desc = "Move up by display line (respect wrapping)" }
)

-- Better 'J' behavior
vim.keymap.set("n", "J", "mzJ`z", { desc = "Join lines without moving cursor" })

-- Center screen when jumping
vim.keymap.set("n", "n", "nzzzv", { desc = "Next search result and unfold (centered)" })
vim.keymap.set("n", "N", "Nzzzv", { desc = "Previous search result and unfold (centered)" })
vim.keymap.set("n", "<C-d>", "<C-d>zz", { desc = "Scroll half page down (centered)" })
vim.keymap.set("n", "<C-u>", "<C-u>zz", { desc = "Scroll half page up (centered)" })

-- Replay last macro
vim.keymap.set("n", "Q", "@q", { desc = "Replay last recorded macro" })

-- Void register delete and paste
vim.keymap.set({ "n", "v" }, "<leader>d", [["_d]], { desc = "Delete without copying" })
vim.keymap.set("n", "x", '"_x', { desc = "Delete character" })

-- Yank into clipboard and paste from clipboard
vim.keymap.set({ "n", "v" }, "<leader>y", [["+y]])
vim.keymap.set("n", "<leader>Y", [["+Y]])
vim.keymap.set({ "n", "v" }, "<leader>p", [["+p]])
vim.keymap.set("n", "<leader>P", [["+P]])

-- Make <C-c> work like <Esc>
vim.keymap.set("i", "<C-c>", "<Esc>", { desc = "Exit insert mode (like Esc)" })
-- Clear highlights on search when pressing <C-c> in normal mode
vim.keymap.set("n", "<C-c>", "<cmd>nohlsearch<CR>", { desc = "Clear search highlights" })

-- Replace all instances of whatever is under cursor (on line)
vim.keymap.set(
	"n",
	"<leader>s",
	[[:s/\<<C-r><C-w>\>//gI<Left><Left><Left>]],
	{ desc = "Replace word under cursor on current line" }
)

-- Buffer navigation - ]b [b feels bad in a pt-latin keyboard
-- vim.keymap.set("n", "<leader>bn", "<cmd>bnext<CR>")
-- vim.keymap.set("n", "<leader>bp", "<cmd>bprevious<CR>")

-- Location list navigation
vim.keymap.set("n", "<leader>k", "<cmd>lnext<CR>zz", { desc = "Next location list item (centered)" })
vim.keymap.set("n", "<leader>j", "<cmd>lprev<CR>zz", { desc = "Previous location list item (centered)" })

-- Quickfix list navigation and toggling
vim.keymap.set("n", "<leader>cl", ":cclose<CR>", { silent = true, desc = "Close quickfix list" })
vim.keymap.set("n", "<leader>co", ":copen<CR>", { silent = true, desc = "Open quickfix list" })
vim.keymap.set("n", "<C-j>", "<cmd>cnext<CR>zz", { desc = "Next quickfix item (centered)" })
vim.keymap.set("n", "<C-k>", "<cmd>cprev<CR>zz", { desc = "Previous quickfix item (centered)" })

-- LSP and diagnostics
vim.keymap.set("n", "<leader>li", ":checkhealth vim.lsp<CR>", { desc = "Check LSP health" })
vim.keymap.set("n", "<leader>q", vim.diagnostic.setloclist, { desc = "Open diagnostic quickfix list" })

-- Undo tree
vim.keymap.set("n", "<leader>u", vim.cmd.UndotreeToggle, { desc = "Toggle undo tree" })

-- Exit terminal mode
vim.keymap.set("t", "<Esc><Esc>", "<C-\\><C-n>", { desc = "Exit terminal mode" })

-- Make file executable
vim.keymap.set("n", "<leader>x", "<cmd>!chmod +x %<CR>", { silent = true, desc = "Make current file executable" })

-- Reload without exiting vim
vim.keymap.set("n", "<leader>rl", function()
	vim.cmd("so $MYVIMRC")
	print("Configuration reloaded!")
end, { desc = "Reload Neovim configuration" })

-- Quick edit configuration file
vim.keymap.set("n", "<leader>rc", "<cmd>e $MYVIMRC<CR>", { desc = "Edit Neovim config file" })

-- Open Mason
vim.keymap.set("n", "<leader>pm", "<cmd>Mason<cr>", { desc = "Open Mason" })

-- List all plugins
vim.keymap.set("n", "<leader>pl", "<cmd>lua vim.pack.update(nil, { offline = true })<cr>", { desc = "List plugins" })

-- Update all plugins
vim.keymap.set("n", "<leader>pu", "<cmd>lua vim.pack.update()<cr>", { desc = "update plugins" })

-- File finder
vim.keymap.set("n", "<leader>ff", function()
	require("fff").find_files()
end, { desc = "FFFind files" })

-- File grep
vim.keymap.set("n", "<leader>fg", function()
	require("fff").live_grep()
end, { desc = "Live Grep" })

-- Diagnostic Config & Keymaps
vim.diagnostic.config({
	update_in_insert = false,
	severity_sort = true,
	float = { border = "rounded", source = "if_many" },
	underline = { severity = { min = vim.diagnostic.severity.WARN } },

	-- Can switch between these as you prefer
	virtual_text = true, -- Text shows up at the end of the line
	virtual_lines = false, -- Text shows up underneath the line, with virtual lines

	-- Auto open the float, so you can easily read the errors when jumping with `[d` and `]d`
	jump = { float = true },
})

vim.keymap.set("n", "<C-h>", "<cmd>TmuxNavigateLeft<cr>", { silent = true, desc = "Navigate Left" })
vim.keymap.set("n", "<C-Left>", "<cmd>TmuxNavigateLeft<cr>", { silent = true, desc = "Navigate Left" })
-- vim.keymap.set("n", "<C-j>", "<cmd>TmuxNavigateDown<cr>", { silent = true, desc = "Navigate Down" })
vim.keymap.set("n", "<C-Down>", "<cmd>TmuxNavigateDown<cr>", { silent = true, desc = "Navigate Down" })
-- vim.keymap.set("n", "<C-k>", "<cmd>TmuxNavigateUp<cr>", { silent = true, desc = "Navigate Up" })
vim.keymap.set("n", "<C-Up>", "<cmd>TmuxNavigateUp<cr>", { silent = true, desc = "Navigate Up" })
vim.keymap.set("n", "<C-l>", "<cmd>TmuxNavigateRight<cr>", { silent = true, desc = "Navigate Right" })
vim.keymap.set("n", "<C-Right>", "<cmd>TmuxNavigateRight<cr>", { silent = true, desc = "Navigate Right" })
