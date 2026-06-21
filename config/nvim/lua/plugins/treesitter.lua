vim.pack.add({
    "https://github.com/nvim-treesitter/nvim-treesitter",
})
require("nvim-treesitter").setup({
    -- Directory to install parser and queries to (prepend to `runtimepath` to have priority)
    install_dir = vim.fn.stdpath("data") .. "/site",
})
require("nvim-treesitter").install({
    "vim",
    "rust",
    "c",
    "c_sharp",
    "go",
    "html",
    "css",
    "javascript",
    "json",
    "lua",
    "markdown",
    "python",
    "bash",
})
