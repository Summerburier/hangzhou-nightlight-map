$ErrorActionPreference = 'Stop'
$server = Join-Path $PSScriptRoot 'data/mysql-8.4.11-winx64/bin/mysqld.exe'
$storage = Join-Path $PSScriptRoot 'data/mysql-db'
$arguments = @('--no-defaults', "--datadir=`"$storage`"", '--bind-address=127.0.0.1', '--mysqlx=OFF', '--port=3306', '--local-infile=OFF')
Start-Process -FilePath $server -ArgumentList $arguments -WindowStyle Hidden -PassThru
