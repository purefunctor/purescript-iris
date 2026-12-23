module Main where

import Library (class Sub, Box(..), super)

viaSuperclass :: forall a. Sub a => a -> Int
viaSuperclass value = super value

result :: Int
result = viaSuperclass (Box 42)
