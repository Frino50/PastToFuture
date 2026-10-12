package Game.Interface
{
   import flash.display.MovieClip;
   import flash.display.SimpleButton;
   import flash.events.MouseEvent;
   import flash.net.*;
   
   public class Cover extends MovieClip
   {
      
      public var btn_playmore:SimpleButton;
      
      public var btn_twitter:SimpleButton;
      
      public var btn_sponsor:SimpleButton;
      
      public var btn_developer:SimpleButton;
      
      public var btn_facebook:SimpleButton;
      
      public var btn_continue:SimpleButton;
      
      public var btn_newgame:SimpleButton;
      
      private var mGF:*;
      
      private var dispCont:*;
      
      public function Cover()
      {
         super();
      }
      
      public function init(param1:*) : *
      {
         this.mGF = param1;
         this.dispCont = this.mGF.contMENU;
         this.dispCont.addChild(this);
         this.cacheAsBitmap = true;
         this.x = 0;
         this.y = 0;
         this.btn_newgame.addEventListener(MouseEvent.CLICK,this.newgameClick,false,0,true);
         this.btn_continue.addEventListener(MouseEvent.CLICK,this.continueClick,false,0,true);
         this.btn_playmore.addEventListener(MouseEvent.CLICK,this.playmoreClick,false,0,true);
         this.btn_developer.addEventListener(MouseEvent.CLICK,this.developerClick,false,0,true);
         this.btn_sponsor.addEventListener(MouseEvent.CLICK,this.sponsorClick,false,0,true);
         this.btn_facebook.addEventListener(MouseEvent.CLICK,this.facebookClick,false,0,true);
         this.btn_twitter.addEventListener(MouseEvent.CLICK,this.twitterClick,false,0,true);
         trace("init cover ... ok !");
         this.mGF.soundMgr.playBgmCover();
         this.mGF.datMgr.resetGameData();
         trace("string 0=" + String.fromCharCode(0));
         var _loc2_:String = "1,1000,20,30,66";
         var _loc3_:* = _loc2_.split(",");
         trace("a0=" + _loc3_[0] + "a1=" + _loc3_[1] + "a2=" + _loc3_[2] + "a3=" + _loc3_[3]);
         trace("test val = " + int(String("0075")));
      }
      
      public function destroy() : *
      {
         this.btn_newgame.removeEventListener(MouseEvent.CLICK,this.newgameClick);
         this.btn_continue.removeEventListener(MouseEvent.CLICK,this.continueClick);
         this.btn_playmore.removeEventListener(MouseEvent.CLICK,this.playmoreClick);
         this.btn_developer.removeEventListener(MouseEvent.CLICK,this.developerClick);
         this.btn_sponsor.removeEventListener(MouseEvent.CLICK,this.sponsorClick);
         this.btn_facebook.removeEventListener(MouseEvent.CLICK,this.facebookClick);
         this.btn_twitter.removeEventListener(MouseEvent.CLICK,this.twitterClick);
         this.dispCont.removeChild(this);
         this.dispCont = null;
         this.mGF = null;
         trace("destroy cover ... ok !");
      }
      
      private function newgameClick(param1:MouseEvent) : void
      {
         var _loc2_:* = new cover_hero_select_mc();
         _loc2_.init(this.mGF);
         this.destroy();
      }
      
      private function continueClick(param1:MouseEvent) : void
      {
      }
      
      private function playmoreClick(param1:MouseEvent) : void
      {
         var _loc2_:URLRequest = new URLRequest(this.mGF.hostMgr._link_sponsor);
         navigateToURL(_loc2_,"_blank");
      }
      
      private function developerClick(param1:MouseEvent) : void
      {
         var _loc2_:URLRequest = new URLRequest(this.mGF.hostMgr._link_developer);
         navigateToURL(_loc2_,"_blank");
      }
      
      private function sponsorClick(param1:MouseEvent) : void
      {
         var _loc2_:URLRequest = new URLRequest(this.mGF.hostMgr._link_sponsor);
         navigateToURL(_loc2_,"_blank");
      }
      
      private function facebookClick(param1:MouseEvent) : void
      {
         var _loc2_:URLRequest = new URLRequest("http://www.facebook.com/pages/ArtLogicGames/73953738198");
         navigateToURL(_loc2_,"_blank");
      }
      
      private function twitterClick(param1:MouseEvent) : void
      {
         var _loc2_:URLRequest = new URLRequest("http://twitter.com/#!/Artlogicgames");
         navigateToURL(_loc2_,"_blank");
      }
   }
}

