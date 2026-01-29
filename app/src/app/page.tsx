"use client";

import { useState } from "react";
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from "@/components/ui/card";
import { Button } from "@/components/ui/button";
import { useAccount, useConnect, useDisconnect } from "wagmi";
import { useWallet } from "@solana/wallet-adapter-react";
import { WalletMultiButton } from "@solana/wallet-adapter-react-ui";
import { formatAddress, formatAmount } from "@/lib/utils";
import {
  ArrowRight,
  Wallet,
  ArrowLeftRight,
  Landmark,
  CheckCircle2,
  Circle,
  Loader2
} from "lucide-react";

type Step = {
  id: number;
  title: string;
  description: string;
  status: "pending" | "active" | "completed";
  chain: "eth" | "sol" | "bridge";
};

export default function Home() {
  const [currentStep, setCurrentStep] = useState(1);
  const [isProcessing, setIsProcessing] = useState(false);

  // Ethereum wallet
  const { address: ethAddress, isConnected: isEthConnected } = useAccount();
  const { connect, connectors } = useConnect();
  const { disconnect: disconnectEth } = useDisconnect();

  // Solana wallet
  const { publicKey: solAddress, connected: isSolConnected, disconnect: disconnectSol } = useWallet();

  // Demo balances (실제로는 컨트랙트에서 조회)
  const ethDecipher = 70000;
  const solDecipher = 0;
  const solUsdc = 0;
  const ethUsdc = 0;

  const steps: Step[] = [
    {
      id: 1,
      title: "ETH 잔액 확인",
      description: `70,000 DECIPHER 보유 중`,
      status: currentStep > 1 ? "completed" : currentStep === 1 ? "active" : "pending",
      chain: "eth",
    },
    {
      id: 2,
      title: "Bridge ETH → SOL",
      description: "180 DECIPHER 전송",
      status: currentStep > 2 ? "completed" : currentStep === 2 ? "active" : "pending",
      chain: "bridge",
    },
    {
      id: 3,
      title: "담보 예치",
      description: "DefiWorld에 DECIPHER 예치",
      status: currentStep > 3 ? "completed" : currentStep === 3 ? "active" : "pending",
      chain: "sol",
    },
    {
      id: 4,
      title: "USDC 대출",
      description: "100 USDC 차입",
      status: currentStep > 4 ? "completed" : currentStep === 4 ? "active" : "pending",
      chain: "sol",
    },
    {
      id: 5,
      title: "Bridge SOL → ETH",
      description: "100 USDC 전송",
      status: currentStep > 5 ? "completed" : currentStep === 5 ? "active" : "pending",
      chain: "bridge",
    },
  ];

  const handleStepAction = async (stepId: number) => {
    setIsProcessing(true);
    // Simulate transaction delay
    await new Promise((resolve) => setTimeout(resolve, 2000));
    setCurrentStep(stepId + 1);
    setIsProcessing(false);
  };

  const getStepIcon = (status: Step["status"]) => {
    if (status === "completed") return <CheckCircle2 className="h-5 w-5 text-green-500" />;
    if (status === "active") return <Circle className="h-5 w-5 text-primary fill-primary" />;
    return <Circle className="h-5 w-5 text-muted-foreground" />;
  };

  const getChainBadge = (chain: Step["chain"]) => {
    if (chain === "eth") return <span className="text-xs px-2 py-0.5 rounded-full bg-[hsl(231,65%,60%)]/20 text-[hsl(231,65%,60%)]">Ethereum</span>;
    if (chain === "sol") return <span className="text-xs px-2 py-0.5 rounded-full bg-[hsl(280,100%,70%)]/20 text-[hsl(280,100%,70%)]">Solana</span>;
    return <span className="text-xs px-2 py-0.5 rounded-full bg-primary/20 text-primary">CCIP</span>;
  };

  return (
    <main className="min-h-screen p-8">
      <div className="max-w-7xl mx-auto">
        {/* Header */}
        <div className="flex items-center justify-between mb-8">
          <div>
            <h1 className="text-3xl font-bold">ETH-SOL Bridge</h1>
            <p className="text-muted-foreground mt-1">
              Chainlink CCIP를 이용한 크로스체인 DeFi 데모
            </p>
          </div>
          <div className="flex items-center gap-2">
            <ArrowLeftRight className="h-6 w-6 text-primary" />
          </div>
        </div>

        <div className="grid grid-cols-1 lg:grid-cols-4 gap-6">
          {/* Left Panel - Wallet Status */}
          <div className="lg:col-span-1 space-y-4">
            {/* Ethereum Wallet */}
            <Card>
              <CardHeader className="pb-3">
                <CardTitle className="text-base flex items-center gap-2">
                  <div className="w-2 h-2 rounded-full bg-[hsl(231,65%,60%)]" />
                  Ethereum
                </CardTitle>
                <CardDescription>Sepolia Testnet</CardDescription>
              </CardHeader>
              <CardContent className="space-y-3">
                {isEthConnected ? (
                  <>
                    <div className="text-sm">
                      <span className="text-muted-foreground">주소:</span>
                      <span className="ml-2 font-mono">{formatAddress(ethAddress!)}</span>
                    </div>
                    <div className="space-y-1">
                      <div className="flex justify-between text-sm">
                        <span>DECIPHER</span>
                        <span className="font-semibold">{formatAmount(ethDecipher, 0)}</span>
                      </div>
                      <div className="flex justify-between text-sm">
                        <span>USDC</span>
                        <span className="font-semibold">{formatAmount(ethUsdc, 0)}</span>
                      </div>
                    </div>
                    <Button
                      variant="outline"
                      size="sm"
                      className="w-full"
                      onClick={() => disconnectEth()}
                    >
                      연결 해제
                    </Button>
                  </>
                ) : (
                  <Button
                    variant="ethereum"
                    className="w-full"
                    onClick={() => connect({ connector: connectors[0] })}
                  >
                    <Wallet className="h-4 w-4" />
                    지갑 연결
                  </Button>
                )}
              </CardContent>
            </Card>

            {/* Solana Wallet */}
            <Card>
              <CardHeader className="pb-3">
                <CardTitle className="text-base flex items-center gap-2">
                  <div className="w-2 h-2 rounded-full bg-[hsl(280,100%,70%)]" />
                  Solana
                </CardTitle>
                <CardDescription>Devnet</CardDescription>
              </CardHeader>
              <CardContent className="space-y-3">
                {isSolConnected ? (
                  <>
                    <div className="text-sm">
                      <span className="text-muted-foreground">주소:</span>
                      <span className="ml-2 font-mono">{formatAddress(solAddress!.toString())}</span>
                    </div>
                    <div className="space-y-1">
                      <div className="flex justify-between text-sm">
                        <span>DECIPHER</span>
                        <span className="font-semibold">{formatAmount(solDecipher, 0)}</span>
                      </div>
                      <div className="flex justify-between text-sm">
                        <span>USDC</span>
                        <span className="font-semibold">{formatAmount(solUsdc, 0)}</span>
                      </div>
                    </div>
                    <Button
                      variant="outline"
                      size="sm"
                      className="w-full"
                      onClick={() => disconnectSol()}
                    >
                      연결 해제
                    </Button>
                  </>
                ) : (
                  <WalletMultiButton className="!bg-[hsl(280,100%,70%)] hover:!bg-[hsl(280,100%,60%)] !h-10 !rounded-lg !text-sm !font-medium w-full justify-center" />
                )}
              </CardContent>
            </Card>
          </div>

          {/* Center - Flow Steps */}
          <div className="lg:col-span-2">
            <Card className="h-full">
              <CardHeader>
                <CardTitle className="flex items-center gap-2">
                  <Landmark className="h-5 w-5" />
                  크로스체인 DeFi 플로우
                </CardTitle>
                <CardDescription>
                  DECIPHER를 담보로 USDC 대출받기
                </CardDescription>
              </CardHeader>
              <CardContent className="space-y-4">
                {steps.map((step, index) => (
                  <div key={step.id} className="relative">
                    {/* Connection line */}
                    {index < steps.length - 1 && (
                      <div className="absolute left-[10px] top-[28px] w-0.5 h-[calc(100%+8px)] bg-border" />
                    )}

                    <div className={`flex items-start gap-4 p-4 rounded-lg transition-colors ${
                      step.status === "active" ? "bg-accent" : ""
                    }`}>
                      <div className="mt-0.5">{getStepIcon(step.status)}</div>
                      <div className="flex-1">
                        <div className="flex items-center gap-2">
                          <span className="font-medium">{step.title}</span>
                          {getChainBadge(step.chain)}
                        </div>
                        <p className="text-sm text-muted-foreground mt-1">
                          {step.description}
                        </p>
                        {step.status === "active" && (
                          <Button
                            className="mt-3"
                            size="sm"
                            disabled={isProcessing || (!isEthConnected && step.chain === "eth") || (!isSolConnected && step.chain === "sol")}
                            onClick={() => handleStepAction(step.id)}
                          >
                            {isProcessing ? (
                              <>
                                <Loader2 className="h-4 w-4 animate-spin" />
                                처리 중...
                              </>
                            ) : (
                              <>
                                실행
                                <ArrowRight className="h-4 w-4" />
                              </>
                            )}
                          </Button>
                        )}
                      </div>
                    </div>
                  </div>
                ))}

                {currentStep > 5 && (
                  <div className="p-4 rounded-lg bg-green-500/10 border border-green-500/20">
                    <div className="flex items-center gap-2 text-green-500">
                      <CheckCircle2 className="h-5 w-5" />
                      <span className="font-medium">모든 단계 완료!</span>
                    </div>
                    <p className="text-sm text-muted-foreground mt-1">
                      성공적으로 크로스체인 DeFi 플로우를 완료했습니다.
                    </p>
                  </div>
                )}
              </CardContent>
            </Card>
          </div>

          {/* Right Panel - Transaction History */}
          <div className="lg:col-span-1">
            <Card className="h-full">
              <CardHeader>
                <CardTitle className="text-base">트랜잭션 히스토리</CardTitle>
              </CardHeader>
              <CardContent>
                <div className="text-sm text-muted-foreground text-center py-8">
                  아직 트랜잭션이 없습니다
                </div>
              </CardContent>
            </Card>
          </div>
        </div>

        {/* Footer */}
        <div className="mt-8 text-center text-sm text-muted-foreground">
          <p>Powered by Chainlink CCIP | Sepolia Testnet ↔ Solana Devnet</p>
        </div>
      </div>
    </main>
  );
}
