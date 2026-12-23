module Main where

import Library (Parameter(..), Proxy(..), Signature(..), UsesParameter, UsesSignature)

parameter :: UsesParameter
parameter = Parameter Proxy

signature :: UsesSignature
signature = Signature
