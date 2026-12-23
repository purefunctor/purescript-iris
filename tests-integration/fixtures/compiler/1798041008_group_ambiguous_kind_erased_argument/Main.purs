module Main where

data Proxy a = Proxy

type Const a b = a

data Data = Data (forall (a :: Const Type Erased). Proxy Phantom) (Proxy Erased)

data Phantom a = Phantom Data

data Erased a = Erased Data
