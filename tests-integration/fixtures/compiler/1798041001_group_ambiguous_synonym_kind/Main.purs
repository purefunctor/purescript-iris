module Main where

data Proxy a = Proxy

data Fix a = Fix Applied

type Applied = Fix Proxy

identity :: Applied -> Fix Proxy
identity applied = applied
