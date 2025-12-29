@echo off
REM 养老金计算器 CLI 编译脚本

echo ========================================
echo   养老金计算器 CLI - 编译脚本
echo ========================================
echo.

REM 检查环境变量
echo [1/2] 检查环境变量...
if "%ZHIPU_API_KEY%"=="" (
    echo   警告: ZHIPU_API_KEY 环境变量未设置
    echo.
    echo   请先设置环境变量：
    echo     set ZHIPU_API_KEY=your_key_here
    echo.
    echo   获取 API Key: https://open.bigmodel.cn/
    echo.
    pause
    exit /b 1
)
echo   OK: ZHIPU_API_KEY 已设置
echo.

REM 编译
echo [2/2] 编译中...
cargo build --bin pension-cli --features pension-cli --release

if %ERRORLEVEL% EQU 0 (
    echo.
    echo ========================================
    echo   编译成功!
    echo ========================================
    echo.
    echo 可执行文件: target\release\pension-cli.exe
    echo.
    echo 运行方式:
    echo   .\target\release\pension-cli.exe
    echo.
    echo 或指定当地平均工资:
    echo   .\target\release\pension-cli.exe --local-avg-wage 10000
    echo.
) else (
    echo.
    echo ========================================
    echo   编译失败!
    echo ========================================
    echo.
)

pause
