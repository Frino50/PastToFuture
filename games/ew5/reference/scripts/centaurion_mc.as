package
{
   import Game.System.GameObject.Character.Centaurion;
   
   [Embed(source="/_assets/assets.swf", symbol="symbol1231")]
   public dynamic class centaurion_mc extends Centaurion
   {
      
      public function centaurion_mc()
      {
         super();
         addFrameScript(24,this.frame25,56,this.frame57,112,this.frame113,132,this.frame133,143,this.frame144,153,this.frame154,172,this.frame173,222,this.frame223);
      }
      
      internal function frame25() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame57() : *
      {
         gotoAndPlay("move");
      }
      
      internal function frame113() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame133() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame144() : *
      {
         gotoAndPlay("hit_stun");
      }
      
      internal function frame154() : *
      {
         gotoAndPlay("fly");
      }
      
      internal function frame173() : *
      {
         gotoAndPlay("standby");
      }
      
      internal function frame223() : *
      {
         stop();
      }
   }
}

