module Main where

data Proxy a = Proxy

data First = First (Proxy Phantom) (Proxy Phantom)

data Second = Second (Proxy Phantom) First

data Phantom a = Phantom Second
