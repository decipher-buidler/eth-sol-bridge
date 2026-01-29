// SPDX-License-Identifier: MIT
pragma solidity ^0.8.24;

import "@openzeppelin/contracts/token/ERC20/ERC20.sol";
import "@openzeppelin/contracts/token/ERC20/extensions/ERC20Burnable.sol";
import "@openzeppelin/contracts/access/Ownable.sol";

/**
 * @title DecipherToken
 * @notice ERC-20 DECIPHER 토큰 (크로스체인 브릿지용)
 * @dev 간단한 ERC-20 토큰, 브릿지 컨트랙트에서 mint/burn 가능
 */
contract DecipherToken is ERC20, ERC20Burnable, Ownable {
    /// @notice 브릿지 컨트랙트 주소
    address public bridge;

    /// @notice 브릿지만 호출 가능
    modifier onlyBridge() {
        require(msg.sender == bridge, "DecipherToken: caller is not bridge");
        _;
    }

    constructor(
        address initialOwner
    ) ERC20("Decipher Token", "DECIPHER") Ownable(initialOwner) {
        // 초기 발행: 70,000 DECIPHER (데모용)
        _mint(initialOwner, 70_000 * 10 ** decimals());
    }

    /**
     * @notice 브릿지 컨트랙트 설정
     * @param _bridge 브릿지 컨트랙트 주소
     */
    function setBridge(address _bridge) external onlyOwner {
        bridge = _bridge;
    }

    /**
     * @notice 브릿지에서 토큰 민팅 (Solana에서 돌아올 때)
     * @param to 수신자 주소
     * @param amount 민팅할 수량
     */
    function bridgeMint(address to, uint256 amount) external onlyBridge {
        _mint(to, amount);
    }

    /**
     * @notice 브릿지에서 토큰 소각 (Solana로 보낼 때)
     * @param from 소각할 주소
     * @param amount 소각할 수량
     */
    function bridgeBurn(address from, uint256 amount) external onlyBridge {
        _burn(from, amount);
    }
}
