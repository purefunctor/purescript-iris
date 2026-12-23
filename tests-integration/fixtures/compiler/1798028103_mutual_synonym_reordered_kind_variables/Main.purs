module Main where

data Proxy a = Proxy

type S f a = { proxy :: Proxy (f a), next :: D a f }
data D a f = D (S f a) | Stop

foreign import data F :: Symbol -> Int

next :: D "x" F -> D "x" F
next value = case value of
  D fields -> fields.next
  Stop -> Stop

proxy :: S F "x" -> Proxy (F "x")
proxy fields = fields.proxy
