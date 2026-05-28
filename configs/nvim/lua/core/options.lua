-- [[ Options ]]

-- [[ General ]]
vim.opt.number = true -- Show line numbers
vim.opt.relativenumber = true -- Show line number relative to the current line
vim.opt.cursorline = true -- Highlight current line
vim.opt.scrolloff = 8 -- Never show less than 8 lines under or above the current line

-- [[ Behavior ]]
vim.opt.autoindent = true -- Enable automatic indentation
vim.opt.breakindent = true
vim.opt.linebreak = true
vim.opt.iskeyword:append("-") -- Consider words with "-" inside as a single word
vim.opt.showmatch = true -- Highlight all words that match search
vim.opt.matchtime = 2
vim.opt.updatetime = 50
vim.opt.timeoutlen = 500
vim.opt.confirm = true

-- [[ Indetation ]]
vim.opt.tabstop = 4 -- 4 space indentation
vim.opt.softtabstop = 4
vim.opt.shiftwidth = 4
vim.opt.expandtab = true

-- [[ Search ]]
vim.opt.ignorecase = true
vim.opt.smartcase = true
vim.opt.grepprg = "rg --vimgrep"
vim.opt.grepformat = "%f:%1:%c:%m"
vim.opt.inccommand = "split"

-- [[ UI ]]
vim.opt.showmode = false -- Don't show mode on the bottom of the screen because the plugin already shows it
vim.opt.signcolumn = "yes" -- Can show signs on the left column
vim.opt.fillchars:append({ eob = " " })
vim.opt.termguicolors = true
vim.opt.list = true
vim.opt.listchars = { tab = "» ", trail = "·", nbsp = "␣" }

-- [[ Undo ]]
vim.opt.swapfile = false
vim.opt.backup = false
vim.opt.writebackup = false
vim.opt.undofile = true
vim.opt.undodir = os.getenv("HOME") .. "/.vim/undodir"

-- [[ Fold ]]
vim.opt.foldmethod = "expr"
vim.opt.foldexpr = "v:lua.vim.treesitter.foldexpr()"
vim.opt.foldlevel = 99

--[[ File and path ]]
vim.opt.path:append("**")
vim.opt.autoread = true

-- [[ Windows and buffers ]]
vim.opt.splitright = true
vim.opt.splitbelow = true
vim.opt.completeopt = "menuone,noinsert,noselect"
vim.opt.selection = "inclusive"
vim.opt.wildignorecase = true

-- [[ Diff ]]
vim.opt.diffopt:append("vertical")
vim.opt.diffopt:append("algorithm:patience")
vim.opt.diffopt:append("linematch:60")
