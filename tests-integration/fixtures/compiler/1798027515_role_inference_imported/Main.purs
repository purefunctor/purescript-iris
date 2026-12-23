module Main where

import Library (Declared, Phantom, Synonym)

data Imported a b c = Imported (Phantom a) (Declared b) (Synonym c)
