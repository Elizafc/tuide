vim.pack.add({
    {
        src = "https://github.com/ThePrimeagen/harpoon",
        version = "harpoon2",
    },
    "https://github.com/nvim-lua/plenary.nvim",
})

require("mini.bufremove").setup()
require("mini.pick").setup({
    window = {
        config = function()
            local height = math.floor(0.618 * vim.o.lines)
            local width = math.floor(0.618 * vim.o.columns)
            return {
                anchor = "Nw",
                height = height,
                width = width,
                row = math.floor((vim.o.lines - height) / 2),
                col = math.floor((vim.o.columns - width) / 2),
            }
        end,
    },
})

require("harpoon"):setup({
    settings = {
        save_on_toggle = true,
        sync_on_ui_close = true,
        key = function()
            return vim.loop.cwd()
        end,
    },
})

-- mini.pick
vim.keymap.set("n", "<leader>ff", "<cmd>Pick files<CR>")
vim.keymap.set("n", "<leader>fb", "<Cmd>Pick buffers<CR>")
vim.keymap.set("n", "<leader>fd", '<Cmd>Pick diagnostic scope="all"<CR>')
vim.keymap.set("n", "<leader>fg", "<Cmd>Pick grep_live<CR>")
vim.keymap.set("n", "<leader>fh", "<Cmd>Pick help<CR>")

-- Harpoon
vim.keymap.set("n", "<leader>a", function()
    require("harpoon"):list():add()
end)
vim.keymap.set("n", "<C-e>", function()
    require("harpoon").ui:toggle_quick_menu(require("harpoon"):list())
end)

vim.keymap.set("n", "<C-h>", function()
    require("harpoon"):list():select(1)
end)
vim.keymap.set("n", "<C-t>", function()
    require("harpoon"):list():select(2)
end)
vim.keymap.set("n", "<C-n>", function()
    require("harpoon"):list():select(3)
end)
vim.keymap.set("n", "<C-s>", function()
    require("harpoon"):list():select(4)
end)

-- Toggle previous & next buffers stored within Harpoon list
vim.keymap.set("n", "<C-S-P>", function()
    require("harpoon"):list():prev()
end)
vim.keymap.set("n", "<C-S-N>", function()
    require("harpoon"):list():next()
end)
