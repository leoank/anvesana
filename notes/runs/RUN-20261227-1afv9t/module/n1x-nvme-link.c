// SPDX-License-Identifier: GPL-2.0
/*
 * n1x-nvme-link: let the SSD's PCIe link reach L1.2 while the drive is in D3hot, on NVIDIA N1X laptops.
 *
 * The firmware leaves every link power state off. A sleeping drive's link then stays in plain L1 with
 * CLKREQ# asserted, and the SoC's power manager is kept from its deepest state. The same call as
 * omarchy-pkgs' kernel patch 1024 (Ryan Hughes), as a module that can be loaded and taken out.
 * With a link state on, the nvme driver no longer shuts the drive down for suspend-to-idle by itself:
 * boot with nvme.quirks=<vendor>:<device>:simple_suspend.
 */
#include <linux/acpi.h>
#include <linux/module.h>
#include <linux/pci.h>

static int set_links(int state)
{
	struct pci_dev *pdev = NULL;
	int ret, n = 0;

	while ((pdev = pci_get_class(PCI_CLASS_STORAGE_EXPRESS, pdev))) {
		ret = pci_enable_link_state(pdev, state);
		pci_info(pdev, "n1x-nvme-link: link states %#x: %d\n", state, ret);
		if (!ret)
			n++;
	}
	return n;
}

static int __init n1x_nvme_link_init(void)
{
	if (!acpi_dev_present("NVDA6210", NULL, -1))
		return -ENODEV;
	return set_links(PCIE_LINK_STATE_L1 | PCIE_LINK_STATE_L1_1_PCIPM |
			 PCIE_LINK_STATE_L1_2_PCIPM) ? 0 : -EIO;
}

static void __exit n1x_nvme_link_exit(void)
{
	set_links(0);	/* as the firmware leaves them */
}

module_init(n1x_nvme_link_init);
module_exit(n1x_nvme_link_exit);
MODULE_DESCRIPTION("PCI-PM L1.2 for the NVMe link on NVIDIA N1X laptops");
MODULE_LICENSE("GPL");
