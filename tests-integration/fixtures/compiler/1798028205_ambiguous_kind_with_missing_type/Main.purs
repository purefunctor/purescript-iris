module Main where

data Proxy a = Proxy

type Missing = forall a. Proxy a -> NotInScope
