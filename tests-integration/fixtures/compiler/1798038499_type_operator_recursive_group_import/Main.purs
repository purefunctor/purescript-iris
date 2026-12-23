module Main where

import Library (Apply, Proxy, type (?))

apply :: Proxy ? "a" -> Apply Proxy "a"
apply a = a
