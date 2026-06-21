-- [[ UI Settings ]]
vim.pack.add({
    "https://github.com/j-hui/fidget.nvim",
    { src = "https://github.com/catppuccin/nvim", name = "catppuccin" },
    "https://github.com/sainnhe/gruvbox-material",
    "https://github.com/arcticicestudio/nord-vim",
    "https://github.com/folke/tokyonight.nvim",
    "https://github.com/brenoprata10/nvim-highlight-colors",
})

require("fidget").setup({})

require("mini.cursorword").setup()
require("mini.icons").setup()
require("mini.indentscope").setup()
require("mini.statusline").setup()

require("nvim-highlight-colors").setup({
    -- render = "virtual",
    -- virtual_symbol = "●",
    -- virtual_symbol_prefix = " ",
    -- virtual_symbol_suffix = "",
    -- virtual_symbol_position = "eow",
})
