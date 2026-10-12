package
{
   import Game.System.GameObject.Character.Witch;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol349")]
   public dynamic class witch_mc extends Witch
   {
      
      public function witch_mc()
      {
         super();
         addFrameScript(24,this.frame25,48,this.frame49,113,this.frame114,133,this.frame134,144,this.frame145,154,this.frame155,173,this.frame174,228,this.frame229);
      }
      
      internal function frame25() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame49() : *
      {
         gotoAndPlay("move");
      }
      
      internal function frame114() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame134() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame145() : *
      {
         gotoAndPlay("hit_stun");
      }
      
      internal function frame155() : *
      {
         gotoAndPlay("fly");
      }
      
      internal function frame174() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame229() : *
      {
         stop();
      }
   }
}

