module Main where

data Proxy a = Proxy

data Data (a :: Type) = Data Mismatch

data Mismatch = Mismatch (Data Proxy) (Proxy Phantom)

data Phantom a = Phantom Mismatch
