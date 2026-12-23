module Main where

import Library (class Sub, class SymbolSub, Box(..), super, symbolSuper)

viaSuperclass :: forall a. Sub a => a -> Int
viaSuperclass value = super value

result :: Int
result = viaSuperclass (Box 42)

viaSymbolSuperclass :: forall a. SymbolSub a => a -> Int
viaSymbolSuperclass value = symbolSuper value

symbolResult :: Int
symbolResult = viaSymbolSuperclass 43
