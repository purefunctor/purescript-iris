module Main where

data Proxy a = Proxy

data A f g a b = A (B g f b a) (Proxy (f a)) (Proxy (g b)) | Stop
data B g f b a = B (A f g a b)

foreign import data F :: Symbol -> Type
foreign import data G :: Int -> Row Type

unwrap :: A F G "a" 1 -> A F G "a" 1
unwrap value = case value of
  A (B inner) _ _ -> inner
  Stop -> Stop

wrap :: A F G "a" 1 -> B G F 1 "a"
wrap value = B value
