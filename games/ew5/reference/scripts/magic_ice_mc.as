package
{
   import Game.System.GameObject.Ammo.MagicIce;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol4503")]
   public dynamic class magic_ice_mc extends MagicIce
   {
      
      public function magic_ice_mc()
      {
         super();
         addFrameScript(45,this.frame46);
      }
      
      internal function frame46() : *
      {
         stop();
      }
   }
}

