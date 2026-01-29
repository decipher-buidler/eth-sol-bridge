// SPDX-License-Identifier: MIT
pragma solidity ^0.8.24;

import "forge-std/Script.sol";
import "../src/DecipherToken.sol";
import "../src/MockUSDC.sol";
import "../src/CCIPBridge.sol";

contract DeployScript is Script {
    // Sepolia CCIP Router
    address constant SEPOLIA_ROUTER = 0x0BF3dE8c5D3e8A2B34D2BEeB17ABfCeBaf363A59;
    // Sepolia LINK Token
    address constant SEPOLIA_LINK = 0x779877A7B0D9E8603169DdbD7836e478b4624789;

    function run() external {
        uint256 deployerPrivateKey = vm.envUint("PRIVATE_KEY");
        address deployer = vm.addr(deployerPrivateKey);

        vm.startBroadcast(deployerPrivateKey);

        // 1. Deploy DecipherToken
        DecipherToken decipherToken = new DecipherToken(deployer);
        console.log("DecipherToken deployed at:", address(decipherToken));

        // 2. Deploy MockUSDC (테스트넷용)
        MockUSDC usdc = new MockUSDC(deployer);
        console.log("MockUSDC deployed at:", address(usdc));

        // 3. Deploy CCIPBridge
        CCIPBridge bridge = new CCIPBridge(
            SEPOLIA_ROUTER,
            address(decipherToken),
            address(usdc),
            SEPOLIA_LINK
        );
        console.log("CCIPBridge deployed at:", address(bridge));

        // 4. Set bridge address in DecipherToken
        decipherToken.setBridge(address(bridge));
        console.log("Bridge set in DecipherToken");

        vm.stopBroadcast();

        // 배포 결과 저장
        string memory deployments = string(
            abi.encodePacked(
                '{"decipherToken":"',
                vm.toString(address(decipherToken)),
                '","usdc":"',
                vm.toString(address(usdc)),
                '","bridge":"',
                vm.toString(address(bridge)),
                '"}'
            )
        );
        vm.writeFile("deployments.json", deployments);
    }
}
