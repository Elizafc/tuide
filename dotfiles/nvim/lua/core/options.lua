-- [[ Options ]]

-- [[ General ]]
vim.opt.number = true -- Show line numbers
vim.opt.relativenumber = true -- Show line numbers relative to the current line
vim.opt.cursorline = true -- Highlight current line
vim.opt.scrolloff = 8 -- Keep at least 8 lines above/below cursor
vim.opt.clipboard = "unnamedplus" -- Share neovim's clipboard with system's clipboard

-- [[ Behavior ]]
vim.opt.autoindent = true -- Use same indent from previous line
vim.opt.breakindent = true -- Wrap long lines with visual indent
vim.opt.linebreak = true -- Wrap lines at 'breakat' characters, not mid-word
vim.opt.iskeyword:append("-") -- Treat hyphenated words as a single word
vim.opt.showmatch = true -- Briefly jump to matching bracket
vim.opt.matchtime = 2 -- Tenths of a second to show match
vim.opt.updatetime = 50 -- Write swap file and trigger CursorHold after 50ms
vim.opt.timeoutlen = 500 -- Time to wait for mapped key sequence (ms)
vim.opt.confirm = true -- Ask confirmation instead of failing on unsaved changes

-- [[ Indentation ]]
vim.opt.tabstop = 4 -- Number of spaces a <Tab> counts for
vim.opt.softtabstop = 4 -- Number of spaces <Tab> inserts in insert mode
vim.opt.shiftwidth = 4 -- Number of spaces for (auto)indent
vim.opt.expandtab = true -- Insert spaces instead of <Tab> characters

-- [[ Search ]]
vim.opt.ignorecase = true -- Ignore case in search patterns
vim.opt.smartcase = true -- Override ignorecase if pattern contains uppercase
vim.opt.grepprg = "rg --vimgrep" -- External grep program to use
vim.opt.grepformat = "%f:%1:%c:%m" -- Format of 'grepprg' output
vim.opt.inccommand = "split" -- Show live preview for :substitute

-- [[ UI ]]
vim.opt.showmode = false -- Don't show -- INSERT -- (handled by plugin)
vim.opt.signcolumn = "yes" -- Always show sign column (for diagnostics, git, etc.)
vim.opt.fillchars:append({ eob = " " }) -- Replace ~ at end of buffer with space
vim.opt.termguicolors = true -- Enable 24-bit RGB color support
vim.opt.list = true -- Show invisible characters
vim.opt.listchars = { tab = "» ", trail = "·", nbsp = "␣" } -- How to show those chars

-- [[ Undo ]]
vim.opt.swapfile = false -- Disable swap file
vim.opt.backup = false -- Disable automatic backup
vim.opt.writebackup = false -- Disable backup before overwriting a file
vim.opt.undofile = true -- Save undo history persistently
vim.opt.undodir = os.getenv("HOME") .. "/.vim/undodir" -- Where undo files are stored

-- [[ Fold ]]
vim.opt.foldmethod = "expr" -- Folding based on expression
vim.opt.foldexpr = "v:lua.vim.treesitter.foldexpr()" -- Use treesitter for folding
vim.opt.foldlevel = 99 -- Keep all folds open by default

-- [[ File and path ]]
vim.opt.path:append("**") -- Search subdirectories with :find
vim.opt.autoread = true -- Reload files changed outside of Vim

-- [[ Windows and buffers ]]
vim.opt.splitright = true -- New vertical split goes right of current
vim.opt.splitbelow = true -- New horizontal split goes below current
vim.opt.completeopt = "menuone,noinsert,noselect" -- Show menu, don't auto-insert/select
vim.opt.selection = "inclusive" -- Selection includes the last character
vim.opt.wildignorecase = true -- Ignore case when completing filenames

-- [[ Diff ]]
vim.opt.diffopt:append("vertical") -- Start diff in vertical splits
vim.opt.diffopt:append("algorithm:patience") -- Use patience diff algorithm
vim.opt.diffopt:append("linematch:60") -- Try to match lines up to 60 chars
