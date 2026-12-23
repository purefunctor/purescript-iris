module Main where

data Proxy a = Proxy

data Data = Data (Proxy Phantom)

data Phantom a = Phantom Data (Array Int a)
