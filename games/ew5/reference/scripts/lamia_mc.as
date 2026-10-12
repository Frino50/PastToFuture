package
{
   import Game.System.GameObject.Character.Lamia;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1106")]
   public dynamic class lamia_mc extends Lamia
   {
      
      public function lamia_mc()
      {
         super();
         addFrameScript(36,this.frame37,61,this.frame62,119,this.frame120,139,this.frame140,150,this.frame151,160,this.frame161,179,this.frame180,232,this.frame233);
      }
      
      internal function frame37() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame62() : *
      {
         gotoAndPlay("move");
      }
      
      internal function frame120() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame140() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame151() : *
      {
         gotoAndPlay("hit_stun");
      }
      
      internal function frame161() : *
      {
         gotoAndPlay("fly");
      }
      
      internal function frame180() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame233() : *
      {
         stop();
      }
   }
}

