-- [[ Formatting Settings ]]
vim.pack.add({
	"https://github.com/Wansmer/treesj",
})

require("mini.ai").setup()
require("mini.move").setup()
require("mini.surround").setup()

require("treesj").setup()

vim.api.nvim_create_autocmd("BufWritePre", {
	pattern = { "*" },
	callback = function()
		local clients = vim.lsp.get_clients()
		if next(clients) == nil then
			return
		end

		vim.lsp.buf.format({ timeout_ms = 500 })
	end,
})
