// SPDX-License-Identifier: MIT
pragma solidity ^0.8.24;

import "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import "@openzeppelin/contracts/access/Ownable.sol";

/**
 * @title MockUSDC
 * @notice 테스트용 USDC 토큰
 */
contract MockUSDC is ERC20, Ownable {
    constructor(
        address initialOwner
    ) ERC20("USD Coin", "USDC") Ownable(initialOwner) {}

    function decimals() public pure override returns (uint8) {
        return 6;
    }

    /**
     * @notice 테스트용 민팅
     */
    function mint(address to, uint256 amount) external onlyOwner {
        _mint(to, amount);
    }
}
