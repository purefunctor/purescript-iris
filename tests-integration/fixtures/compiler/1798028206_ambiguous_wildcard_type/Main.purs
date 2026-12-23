module Main where

data Proxy a = Proxy

type Synonym = Proxy _

class Member a where
  member :: a -> _
