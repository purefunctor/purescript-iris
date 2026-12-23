module Main where

import Library (class Member, Constructor(..), Proxy(..), Synonym, member)

data Unit = Unit

synonym :: Synonym
synonym _ = 0

instance Member Unit where
  member _ = Unit

constructor :: Constructor
constructor = Constructor Proxy

result :: Unit
result = member (Proxy :: Proxy Int)
