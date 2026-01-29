// SPDX-License-Identifier: MIT
pragma solidity ^0.8.24;

import "@openzeppelin/contracts/token/ERC20/IERC20.sol";
import "@openzeppelin/contracts/token/ERC20/utils/SafeERC20.sol";
import "@openzeppelin/contracts/access/Ownable.sol";
import "@chainlink/contracts-ccip/src/v0.8/ccip/interfaces/IRouterClient.sol";
import "@chainlink/contracts-ccip/src/v0.8/ccip/libraries/Client.sol";
import "@chainlink/contracts-ccip/src/v0.8/ccip/applications/CCIPReceiver.sol";
import "./DecipherToken.sol";

/**
 * @title CCIPBridge
 * @notice Chainlink CCIP를 이용한 Ethereum <-> Solana 브릿지
 * @dev Lock & Mint / Burn & Release 패턴 사용
 */
contract CCIPBridge is CCIPReceiver, Ownable {
    using SafeERC20 for IERC20;

    /// @notice DECIPHER 토큰
    DecipherToken public decipherToken;

    /// @notice USDC 토큰
    IERC20 public usdcToken;

    /// @notice LINK 토큰 (CCIP 수수료용)
    IERC20 public linkToken;

    /// @notice Solana Devnet Chain Selector
    uint64 public constant SOLANA_CHAIN_SELECTOR = 16423721717087811551;

    /// @notice 이벤트: 토큰 전송 시작
    event TokensSent(
        bytes32 indexed messageId,
        uint64 indexed destinationChainSelector,
        address sender,
        address token,
        uint256 amount,
        bytes receiver
    );

    /// @notice 이벤트: 토큰 수신 완료
    event TokensReceived(
        bytes32 indexed messageId,
        uint64 indexed sourceChainSelector,
        address receiver,
        address token,
        uint256 amount
    );

    /// @notice 지원되는 토큰 타입
    enum TokenType {
        DECIPHER,
        USDC
    }

    constructor(
        address _router,
        address _decipherToken,
        address _usdcToken,
        address _linkToken
    ) CCIPReceiver(_router) Ownable(msg.sender) {
        decipherToken = DecipherToken(_decipherToken);
        usdcToken = IERC20(_usdcToken);
        linkToken = IERC20(_linkToken);
    }

    /**
     * @notice DECIPHER 토큰을 Solana로 전송
     * @param amount 전송할 수량
     * @param solanaReceiver Solana 수신자 주소 (bytes)
     */
    function sendDecipherToSolana(
        uint256 amount,
        bytes calldata solanaReceiver
    ) external returns (bytes32 messageId) {
        require(amount > 0, "Amount must be greater than 0");

        // 사용자로부터 토큰 전송받기
        decipherToken.transferFrom(msg.sender, address(this), amount);

        // Lock: 브릿지 컨트랙트에 토큰 보관 (또는 burn)
        // 여기서는 burn 방식 사용
        decipherToken.bridgeBurn(address(this), amount);

        // CCIP 메시지 구성
        Client.EVM2AnyMessage memory message = Client.EVM2AnyMessage({
            receiver: solanaReceiver,
            data: abi.encode(TokenType.DECIPHER, msg.sender, amount),
            tokenAmounts: new Client.EVMTokenAmount[](0),
            extraArgs: "",
            feeToken: address(linkToken)
        });

        // CCIP 수수료 계산
        uint256 fees = IRouterClient(getRouter()).getFee(
            SOLANA_CHAIN_SELECTOR,
            message
        );

        // LINK 토큰으로 수수료 지불
        linkToken.safeTransferFrom(msg.sender, address(this), fees);
        linkToken.approve(getRouter(), fees);

        // CCIP로 메시지 전송
        messageId = IRouterClient(getRouter()).ccipSend(
            SOLANA_CHAIN_SELECTOR,
            message
        );

        emit TokensSent(
            messageId,
            SOLANA_CHAIN_SELECTOR,
            msg.sender,
            address(decipherToken),
            amount,
            solanaReceiver
        );

        return messageId;
    }

    /**
     * @notice USDC를 Solana로 전송
     * @param amount 전송할 수량
     * @param solanaReceiver Solana 수신자 주소 (bytes)
     */
    function sendUSDCToSolana(
        uint256 amount,
        bytes calldata solanaReceiver
    ) external returns (bytes32 messageId) {
        require(amount > 0, "Amount must be greater than 0");

        // 사용자로부터 USDC 전송받기
        usdcToken.safeTransferFrom(msg.sender, address(this), amount);

        // CCIP 메시지 구성 (USDC는 CCIP 네이티브 토큰 전송 사용)
        Client.EVMTokenAmount[] memory tokenAmounts = new Client.EVMTokenAmount[](1);
        tokenAmounts[0] = Client.EVMTokenAmount({
            token: address(usdcToken),
            amount: amount
        });

        Client.EVM2AnyMessage memory message = Client.EVM2AnyMessage({
            receiver: solanaReceiver,
            data: abi.encode(TokenType.USDC, msg.sender, amount),
            tokenAmounts: tokenAmounts,
            extraArgs: "",
            feeToken: address(linkToken)
        });

        // CCIP 수수료 계산
        uint256 fees = IRouterClient(getRouter()).getFee(
            SOLANA_CHAIN_SELECTOR,
            message
        );

        // LINK 토큰으로 수수료 지불
        linkToken.safeTransferFrom(msg.sender, address(this), fees);
        linkToken.approve(getRouter(), fees);

        // USDC approve
        usdcToken.approve(getRouter(), amount);

        // CCIP로 메시지 전송
        messageId = IRouterClient(getRouter()).ccipSend(
            SOLANA_CHAIN_SELECTOR,
            message
        );

        emit TokensSent(
            messageId,
            SOLANA_CHAIN_SELECTOR,
            msg.sender,
            address(usdcToken),
            amount,
            solanaReceiver
        );

        return messageId;
    }

    /**
     * @notice CCIP 메시지 수신 처리 (Solana에서 Ethereum으로)
     * @param message 수신된 CCIP 메시지
     */
    function _ccipReceive(
        Client.Any2EVMMessage memory message
    ) internal override {
        // 메시지 디코딩
        (TokenType tokenType, address receiver, uint256 amount) = abi.decode(
            message.data,
            (TokenType, address, uint256)
        );

        if (tokenType == TokenType.DECIPHER) {
            // Mint: Solana에서 온 DECIPHER 토큰 발행
            decipherToken.bridgeMint(receiver, amount);

            emit TokensReceived(
                message.messageId,
                message.sourceChainSelector,
                receiver,
                address(decipherToken),
                amount
            );
        } else if (tokenType == TokenType.USDC) {
            // USDC는 CCIP에서 자동으로 처리됨
            emit TokensReceived(
                message.messageId,
                message.sourceChainSelector,
                receiver,
                address(usdcToken),
                amount
            );
        }
    }

    /**
     * @notice CCIP 수수료 조회 (DECIPHER)
     * @param amount 전송할 수량
     * @param solanaReceiver Solana 수신자 주소
     */
    function getDecipherFee(
        uint256 amount,
        bytes calldata solanaReceiver
    ) external view returns (uint256) {
        Client.EVM2AnyMessage memory message = Client.EVM2AnyMessage({
            receiver: solanaReceiver,
            data: abi.encode(TokenType.DECIPHER, msg.sender, amount),
            tokenAmounts: new Client.EVMTokenAmount[](0),
            extraArgs: "",
            feeToken: address(linkToken)
        });

        return IRouterClient(getRouter()).getFee(SOLANA_CHAIN_SELECTOR, message);
    }

    /**
     * @notice 긴급 출금 (관리자용)
     */
    function emergencyWithdraw(
        address token,
        uint256 amount
    ) external onlyOwner {
        IERC20(token).safeTransfer(msg.sender, amount);
    }
}
