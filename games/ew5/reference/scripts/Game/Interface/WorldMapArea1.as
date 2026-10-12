package Game.Interface
{
   import flash.display.MovieClip;
   import flash.display.SimpleButton;
   import flash.events.Event;
   import flash.events.MouseEvent;
   import flash.net.*;
   
   public class WorldMapArea1 extends MovieClip
   {
      
      public var btn_playmore:SimpleButton;
      
      public var extra1:MovieClip;
      
      public var trial1:MovieClip;
      
      public var extra2:MovieClip;
      
      public var btn_option:SimpleButton;
      
      public var level1:MovieClip;
      
      public var level2:MovieClip;
      
      public var btn_back:SimpleButton;
      
      public var level3:MovieClip;
      
      public var btn_credit:SimpleButton;
      
      public var btn_achievement:SimpleButton;
      
      public var btn_formation:SimpleButton;
      
      private var mGF:*;
      
      private var dispCont:*;
      
      private var confirmBattle:*;
      
      private var stageID:int = 0;
      
      public function WorldMapArea1()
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
         this.addEventListener(Event.ENTER_FRAME,this.frameHandle,false,0,true);
         this.btn_formation.addEventListener(MouseEvent.CLICK,this.formationClick,false,0,true);
         this.btn_achievement.addEventListener(MouseEvent.CLICK,this.achievementClick,false,0,true);
         this.btn_credit.addEventListener(MouseEvent.CLICK,this.creditClick,false,0,true);
         this.btn_playmore.addEventListener(MouseEvent.CLICK,this.playmoreClick,false,0,true);
         this.btn_option.addEventListener(MouseEvent.CLICK,this.optionClick,false,0,true);
         this.btn_back.addEventListener(MouseEvent.CLICK,this.backClick,false,0,true);
         this.level1.addEventListener(MouseEvent.CLICK,this.level1Click,false,0,true);
         this.level2.addEventListener(MouseEvent.CLICK,this.level2Click,false,0,true);
         this.level3.addEventListener(MouseEvent.CLICK,this.level3Click,false,0,true);
         this.extra1.addEventListener(MouseEvent.CLICK,this.extra1Click,false,0,true);
         this.extra2.addEventListener(MouseEvent.CLICK,this.extra2Click,false,0,true);
         this.trial1.addEventListener(MouseEvent.CLICK,this.trial1Click,false,0,true);
         this.level1.buttonMode = true;
         this.level2.buttonMode = true;
         this.level3.buttonMode = true;
         this.extra1.buttonMode = true;
         this.extra2.buttonMode = true;
         this.trial1.buttonMode = true;
         this.level1.visible = true;
         this.level2.visible = false;
         this.level3.visible = false;
         this.extra1.visible = false;
         this.extra2.visible = false;
         this.trial1.visible = false;
         if(this.mGF.datMgr.stageGetValue("normal",1) >= 1)
         {
            this.level2.visible = true;
         }
         if(this.mGF.datMgr.stageGetValue("normal",2) >= 1)
         {
            this.level3.visible = true;
         }
         if(this.mGF.datMgr.getStageNormalClear() >= 12)
         {
            this.extra1.visible = true;
         }
         if(this.mGF.datMgr.getStageNormalClear() >= 12)
         {
            this.extra2.visible = true;
         }
         if(this.mGF.datMgr.getStageExtraClear() >= 8)
         {
            this.trial1.visible = true;
         }
         this.level1.clear.visible = false;
         this.level2.clear.visible = false;
         this.level3.clear.visible = false;
         this.extra1.clear.visible = false;
         this.extra2.clear.visible = false;
         this.trial1.clear.visible = false;
         if(this.mGF.datMgr.stageGetValue("normal",1) >= 1)
         {
            this.level1.clear.visible = true;
         }
         if(this.mGF.datMgr.stageGetValue("normal",2) >= 1)
         {
            this.level2.clear.visible = true;
         }
         if(this.mGF.datMgr.stageGetValue("normal",3) >= 1)
         {
            this.level3.clear.visible = true;
         }
         if(this.mGF.datMgr.stageGetValue("extra",1) >= 1)
         {
            this.extra1.clear.visible = true;
         }
         if(this.mGF.datMgr.stageGetValue("extra",2) >= 1)
         {
            this.extra2.clear.visible = true;
         }
         if(this.mGF.datMgr.stageGetValue("trial",1) >= 1)
         {
            this.trial1.clear.visible = true;
         }
         this.confirmBattle = new WorldMapAreaConfirm(this.mGF,"","");
      }
      
      public function destroy() : *
      {
         if(this.confirmBattle)
         {
            this.confirmBattle.destroy();
         }
         this.confirmBattle = null;
         this.removeEventListener(Event.ENTER_FRAME,this.frameHandle);
         this.level1.removeEventListener(MouseEvent.CLICK,this.level1Click);
         this.level2.removeEventListener(MouseEvent.CLICK,this.level2Click);
         this.level3.removeEventListener(MouseEvent.CLICK,this.level3Click);
         this.extra1.removeEventListener(MouseEvent.CLICK,this.extra1Click);
         this.extra2.removeEventListener(MouseEvent.CLICK,this.extra2Click);
         this.trial1.removeEventListener(MouseEvent.CLICK,this.trial1Click);
         this.btn_formation.removeEventListener(MouseEvent.CLICK,this.formationClick);
         this.btn_achievement.removeEventListener(MouseEvent.CLICK,this.achievementClick);
         this.btn_credit.removeEventListener(MouseEvent.CLICK,this.creditClick);
         this.btn_playmore.removeEventListener(MouseEvent.CLICK,this.playmoreClick);
         this.btn_option.removeEventListener(MouseEvent.CLICK,this.optionClick);
         this.btn_back.removeEventListener(MouseEvent.CLICK,this.backClick);
         this.dispCont.removeChild(this);
         this.dispCont = null;
         this.mGF = null;
         trace("destroy world ... ok !");
      }
      
      private function formationClick(param1:MouseEvent) : void
      {
         var _loc2_:* = new worldmap_formation_mc();
         _loc2_.init(this.mGF);
      }
      
      private function achievementClick(param1:MouseEvent) : void
      {
         var _loc2_:* = new worldmap_achievement_mc();
         _loc2_.init(this.mGF);
      }
      
      private function creditClick(param1:MouseEvent) : void
      {
         var _loc2_:* = new worldmap_credit_mc();
         _loc2_.init(this.mGF);
      }
      
      private function playmoreClick(param1:MouseEvent) : void
      {
         var _loc2_:URLRequest = new URLRequest(this.mGF.hostMgr._link_sponsor);
         navigateToURL(_loc2_,"_blank");
      }
      
      private function optionClick(param1:MouseEvent) : void
      {
         var _loc2_:* = new worldmap_option_mc();
         _loc2_.init(this.mGF);
      }
      
      private function backClick(param1:MouseEvent) : void
      {
         var _loc2_:* = new worldmap_mc();
         _loc2_.init(this.mGF);
         this.destroy();
      }
      
      private function frameHandle(param1:Event) : void
      {
         var _loc2_:* = undefined;
         if(this.confirmBattle.isOk())
         {
            _loc2_ = new battle_mc();
            _loc2_.init(this.mGF,this.stageID);
            this.destroy();
         }
      }
      
      private function level1Click(param1:MouseEvent) : void
      {
         this.stageID = 1;
         this.confirmBattle.showDialog();
         this.confirmBattle.setTitle("Level 1 - The Stirge Pass");
         this.confirmBattle.setDesc("The roads connecting various hubs within the Realms have been plagued with bandits lately, and their leader was found desecrating the Elven Forest. Defeat him and the Elf Hunters will serve your cause. \nDifficulty: Easy");
         this.confirmBattle.setTarget("Kill the Troll Bandit Leader");
      }
      
      private function level2Click(param1:MouseEvent) : void
      {
         this.stageID = 2;
         this.confirmBattle.showDialog();
         this.confirmBattle.setTitle("Level 2 - The Black Magic");
         this.confirmBattle.setDesc("The Lich Sorcerer\'s devious spells prevented Wizards to conspire against him. The Elderly Wizards will guide you to Hellsgate, only if you help them by slaying the Lich and his otherworldly bodyguards... \nDifficulty: Easy");
         this.confirmBattle.setTarget("Slay the Lich Sorcerer");
      }
      
      private function level3Click(param1:MouseEvent) : void
      {
         this.stageID = 3;
         this.confirmBattle.showDialog();
         this.confirmBattle.setTitle("Level 3 - The Words To Reach The End");
         this.confirmBattle.setDesc("Three items are required for a safe passage to the Hellsgate. One of them, The Words To Reach The End, can be obtained from a Beast Rider - Venom Zephyr - who found The Hellsgate in the first place. \nDifficulty: Easy");
         this.confirmBattle.setTarget("Subdue Venom Zephyr");
      }
      
      private function extra1Click(param1:MouseEvent) : void
      {
         this.stageID = 31;
         this.confirmBattle.showDialog();
         this.confirmBattle.setTitle("Extra 1 - Witches\' Tea Party");
         this.confirmBattle.setDesc("The witches were gathering for a dark ritual - one that toys with mortals\' souls for eternity. They sent you an invitation letter, to see whether you could provide them with better entertainment. \nDifficulty: Very Hard");
         this.confirmBattle.setTarget("Slay the Black Witch");
      }
      
      private function extra2Click(param1:MouseEvent) : void
      {
         this.stageID = 32;
         this.confirmBattle.showDialog();
         this.confirmBattle.setTitle("Extra 2 - The Blood Traitors");
         this.confirmBattle.setDesc("A group of treasonous Vampires who served the Hellsgate has blood-slaved the Gorillas to secretly build a massive underground tunnel to sink the Realms. Slay them all and gain the allegiance of the giant apes. \nDifficulty: Very Hard");
         this.confirmBattle.setTarget("Annihilate the Blood Traitors");
      }
      
      private function trial1Click(param1:MouseEvent) : void
      {
         this.stageID = 51;
         this.confirmBattle.showDialog();
         this.confirmBattle.setTitle("Trial 1 - The Colossus");
         this.confirmBattle.setDesc("The golems dismantled themselves to be rebuilt as Colossus - the ultimate construct that will crush everything including you. The Lamias will have to choose a new master once you nullified this threat.. \nDifficulty: Extremely Hard");
         this.confirmBattle.setTarget("Destroy the Colossus");
      }
   }
}

