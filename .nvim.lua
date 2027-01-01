-- Nix Language Server
local lsp_settings = vim.json.decode(vim.system({ "devenv", "lsp", "--print-config" }):wait().stdout)

vim.lsp.config("nixd", {
	cmd = { "devenv", "lsp" },
	filetypes = { "nix" },
	root_dir = vim.uv.cwd(),
	settings = lsp_settings,
})

-- Activate Rustaceanvim
vim.g.rustaceanvim_project = vim.uv.cwd()

vim.lsp.config("rust-analyzer", {
	settings = {
		["rust-analyzer"] = {
			cargo = {
				allFeatures = true,
			},
		},
	},
})

vim.lsp.enable({ "nixd" })
